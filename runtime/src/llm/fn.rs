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
        let mut prop_fields: Vec<(&str, Value)> =
            vec![(JKEY_TYPE, jstr(p_type)), (JKEY_DESCRIPTION, jstr(p_desc))];
        if p_type == JVAL_ARRAY {
            prop_fields.push(("items", json_obj(vec![(JKEY_TYPE, jstr(JVAL_OBJECT))])));
        }
        prop_entries.push((p_name, json_obj(prop_fields)));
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

/// Loads persisted custom model configurations from `config_path`, returning an empty clean store if absent.
///
/// # Arguments
///
/// - `&Path` - Path to the `models.json` file.
///
/// # Returns
///
/// - `ModelConfigStore` - Loaded custom model profiles or clean empty store.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_model_config_store(config_path: &Path) -> ModelConfigStore {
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
pub(crate) fn save_model_config_store(
    config_path: &Path,
    store: &ModelConfigStore,
) -> Result<(), String> {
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
pub(crate) fn resolve_profile_api_key(profile: &ModelProviderProfile) -> String {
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
pub(crate) fn import_external_agent_model_configs(user_home: &Path) -> Vec<ModelProviderProfile> {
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
pub(crate) fn parse_codex_toml_providers(raw: &str) -> Vec<ModelProviderProfile> {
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
pub(crate) fn parse_opencode_json_providers(raw: &str) -> Vec<ModelProviderProfile> {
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
pub(crate) fn parse_cline_json_providers(raw: &str) -> Vec<ModelProviderProfile> {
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

/// Returns the current Unix epoch timestamp in milliseconds using `chrono::Local` across native and WebAssembly targets.
///
/// # Returns
///
/// - `u64` - Current Unix UTC timestamp in milliseconds (`0` if clock precedes 1970).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn current_llm_epoch_ms() -> u64 {
    current_runtime_epoch_ms()
}

/// Returns the current Unix epoch timestamp in seconds across native, browser, and `guest-wasm` targets.
///
/// # Returns
///
/// - `u64` - Current Unix UTC timestamp in seconds (`0` if clock precedes 1970).
#[must_use]
fn current_llm_epoch_secs() -> u64 {
    current_runtime_epoch_secs()
}

/// Loads the persisted [`SkillUsageStore`] scoped to `engine.user_home()`, returning an empty store when `user_home` is absent so hermetic sessions never read host state.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
///
/// # Returns
///
/// - `SkillUsageStore` - Loaded usage store or clean default.
#[must_use]
fn load_engine_skill_usage(engine: &AgentRuntimeEngine) -> SkillUsageStore {
    let Some(home) = engine.user_home() else {
        return SkillUsageStore::default();
    };
    let path: PathBuf = home.join(AGENT_CONFIG_DIR_NAME).join(SKILL_USAGE_FILE_NAME);
    load_skill_usage_store(&path)
}

/// Formats external progressive Tier 0/1/2 context from a supplied [`ProgressiveContextState`] using ranked, budgeted Tier 0 skill catalog formatting (`min(2% * window, 5_000)` tokens, `<= 1,024`-char descriptions).
///
/// # Arguments
///
/// - `&ProgressiveContextState` - Progressive context state to render.
/// - `&SkillUsageStore` - 30-day half-life usage scores and pinned skill identifiers.
/// - `u64` - Reference Unix UTC timestamp in seconds.
/// - `u64` - Effective model context window size in tokens.
///
/// # Returns
///
/// - `Option<String>` - Formatted external progressive context string or `None` when empty.
#[must_use]
pub(crate) fn build_progressive_system_context_from_state(
    prog: &ProgressiveContextState,
    usage: &SkillUsageStore,
    now_epoch_secs: u64,
    context_window_tokens: u64,
) -> Option<String> {
    if prog.get_discovered().is_empty() && prog.get_active_skills().is_empty() {
        return None;
    }
    let mut sections: Vec<String> = Vec::new();
    if !prog.get_discovered().is_empty() {
        let catalog_lines: Vec<String> = format_budgeted_skill_catalog(
            prog.get_discovered(),
            usage,
            now_epoch_secs,
            context_window_tokens,
        );
        let mut lines: Vec<String> = Vec::with_capacity(catalog_lines.len() + 1);
        lines.push(PROG_TIER0_CONTEXT_HEADING.to_string());
        lines.extend(catalog_lines);
        sections.push(lines.join("\n"));
    }
    let mut active_sorted: Vec<(&String, &LoadedSkill)> = prog.get_active_skills().iter().collect();
    active_sorted
        .sort_by(|lhs: &(&String, &LoadedSkill), rhs: &(&String, &LoadedSkill)| lhs.0.cmp(rhs.0));
    for (skill_id, loaded) in active_sorted.into_iter() {
        sections.push(format!(
            "Active external skill `{skill_id}`:\n{}",
            loaded.get_body_markdown()
        ));
        let mut resources_sorted: Vec<(&String, &String)> =
            loaded.get_loaded_resources().iter().collect();
        resources_sorted
            .sort_by(|lhs: &(&String, &String), rhs: &(&String, &String)| lhs.0.cmp(rhs.0));
        for (res_path, res_body) in resources_sorted.into_iter() {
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
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_plugin_tool_schema(spec: &PluginToolSpec) -> Value {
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

/// Sorts OpenAI-style function tool schemas deterministically by canonical function name so serialized tool JSON bytes remain byte-identical across turns and restarts.
///
/// # Arguments
///
/// - `&mut [Value]` - Tool schema array to sort in place.
fn sort_tool_schemas_canonical(schemas: &mut [Value]) {
    schemas.sort_by(|lhs: &Value, rhs: &Value| {
        let lhs_name: &str = lhs
            .pointer(JPTR_FUNCTION_NAME)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let rhs_name: &str = rhs
            .pointer(JPTR_FUNCTION_NAME)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        lhs_name.cmp(rhs_name)
    });
}

/// Builds the combined OpenAI-style tool schema array containing core workspace tools plus active plugin tools.
///
/// # Arguments
///
/// - `&[PluginToolSpec]` - Active LLM-callable tools contributed by enabled plugins.
///
/// # Returns
///
/// - `Vec<Value>` - Deduplicated JSON tool definitions sorted deterministically by canonical name.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_agent_tool_schemas_with_plugins(plugin_tools: &[PluginToolSpec]) -> Vec<Value> {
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
    sort_tool_schemas_canonical(&mut schemas);
    schemas
}

/// Builds the complete deduplicated tool schema catalog combining core workspace tools, client-control tools, coordination tools (`update_task_charter`, `expand_toolset`), and active plugin tools.
///
/// # Arguments
///
/// - `&[PluginToolSpec]` - Active LLM-callable tools contributed by enabled plugins.
///
/// # Returns
///
/// - `Vec<Value>` - Full unfiltered JSON tool definitions sorted deterministically by canonical name.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_agent_tool_schemas_with_coordination(
    plugin_tools: &[PluginToolSpec],
) -> Vec<Value> {
    let mut schemas: Vec<Value> = build_agent_tool_schemas_with_plugins(plugin_tools);
    let mut seen: HashSet<String> = schemas
        .iter()
        .filter_map(|schema: &Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .map(str::to_string)
        })
        .collect();
    for coord_schema in build_coordination_tool_schemas().into_iter() {
        if let Some(name) = coord_schema
            .pointer(JPTR_FUNCTION_NAME)
            .and_then(|v: &Value| v.as_str())
            && seen.insert(name.to_string())
        {
            schemas.push(coord_schema);
        }
    }
    sort_tool_schemas_canonical(&mut schemas);
    schemas
}

/// Builds a deterministic, cache-stable static runtime environment block (host OS, CPU architecture, device platform, shell guidance, path separator, and workspace root) so models generate accurate OS-appropriate tool calls without invalidating KV prompt cache.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine supplying device platform and workspace root.
///
/// # Returns
///
/// - `String` - Static multi-line runtime environment section with zero volatile timestamps or counters.
#[must_use]
pub(crate) fn build_static_system_environment_block(engine: &AgentRuntimeEngine) -> String {
    let platform: DevicePlatform = engine.device_info().get_platform();
    let host_os: &str = env::consts::OS;
    let host_arch: &str = env::consts::ARCH;
    let is_windows: bool = platform == DevicePlatform::Windows || host_os == "windows";
    let is_sandbox: bool = platform.is_mobile() || platform == DevicePlatform::Web;
    let (shell_name, shell_guidance, path_sep): (String, &str, &str) = if is_sandbox {
        ("sandboxed".to_string(), SYS_ENV_SHELL_GUIDANCE_SANDBOX, "/")
    } else if is_windows {
        (
            "powershell / cmd".to_string(),
            SYS_ENV_SHELL_GUIDANCE_WINDOWS,
            "\\",
        )
    } else {
        #[cfg(not(target_arch = "wasm32"))]
        let detected_shell: String = env::var("SHELL")
            .ok()
            .and_then(|raw: String| {
                Path::new(raw.trim())
                    .file_name()
                    .and_then(|n: &OsStr| n.to_str())
                    .map(|s: &str| s.to_string())
            })
            .filter(|s: &String| !s.is_empty())
            .unwrap_or_else(|| "sh".to_string());
        #[cfg(target_arch = "wasm32")]
        let detected_shell: String = "sh".to_string();
        (detected_shell, SYS_ENV_SHELL_GUIDANCE_POSIX, "/")
    };
    let canon_ws: PathBuf = canonicalize_with_leaf(&engine.workspace_root(), Path::new(""))
        .unwrap_or_else(|_: String| engine.workspace_root());
    let canon_ws_str: String = canon_ws.to_string_lossy().to_string();
    let mut block: String = format!(
        "{SYS_ENV_BLOCK_HEADER}\n- Host OS: {host_os} ({host_arch})\n- Device platform: {}\n- Default shell: {shell_name} ({shell_guidance})\n- Path separator: {path_sep}\n- Workspace root: {canon_ws_str}",
        platform.display_label(),
    );
    if is_workspace_root_broad_home(&canon_ws) {
        block.push_str(SYS_ENV_SCOPE_NOTICE_PREFIX);
        block.push_str(SYS_ENV_BROAD_HOME_WARNING);
    }
    block
}

/// Composes `(primary_system, context_system, env_block)` from `engine` and an explicit [`ProgressiveContextState`] without performing a redundant filesystem scan.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&ProgressiveContextState` - Progressive context state to render into Block 1.
/// - `Option<&str>` - Optional custom system persona.
/// - `u64` - Effective model context window size in tokens.
///
/// # Returns
///
/// - `(String, String, String)` - `(primary_system, frozen_context_system, env_block)`.
#[must_use]
fn compose_system_prompt_parts(
    engine: &AgentRuntimeEngine,
    prog: &ProgressiveContextState,
    custom_system_persona: Option<&str>,
    context_window_tokens: u64,
) -> (String, String, String) {
    let env_block: String = build_static_system_environment_block(engine);
    let mut primary_system: String = format!("{BUILTIN_AGENT_EXECUTION_PROMPT}\n\n{env_block}");
    if let Some(persona) = custom_system_persona {
        let trimmed: &str = persona.trim();
        if !trimmed.is_empty() {
            primary_system.push_str("\n\n");
            primary_system.push_str(trimmed);
        }
    }
    let perm_mode: PermissionMode = engine.device_info().get_permission_mode();
    let mut volatile_parts: Vec<String> = Vec::new();
    let mut perm_block: String = format!("Permission mode: {}", perm_mode.display_label());
    if perm_mode == PermissionMode::PlanReadOnly {
        perm_block.push('\n');
        perm_block.push_str(BUILTIN_PLAN_READONLY_NOTE);
    }
    volatile_parts.push(perm_block);
    let vision_perms: VisionSessionPermissions = engine.vision_permissions();
    if vision_perms.get_screen_share_enabled() || vision_perms.get_camera_enabled() {
        let mut vision_block: String = LIVE_VISION_SYS_HEADER.to_string();
        if vision_perms.get_screen_share_enabled() {
            vision_block.push('\n');
            vision_block.push_str(LIVE_VISION_SYS_SCREEN_ACTIVE);
        }
        if vision_perms.get_camera_enabled() {
            vision_block.push('\n');
            let cam_note: &str = match vision_perms.get_camera_facing() {
                CameraFacing::Front => LIVE_VISION_SYS_CAMERA_FRONT_ACTIVE,
                CameraFacing::Back => LIVE_VISION_SYS_CAMERA_BACK_ACTIVE,
            };
            vision_block.push_str(cam_note);
        }
        volatile_parts.push(vision_block);
    }
    let usage: SkillUsageStore = load_engine_skill_usage(engine);
    if let Some(ext_ctx) = build_progressive_system_context_from_state(
        prog,
        &usage,
        current_llm_epoch_secs(),
        context_window_tokens,
    ) {
        volatile_parts.push(ext_ctx);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ws_root: PathBuf = engine.workspace_root();
        let mut instr_engine: AgentInstructionsEngine = AgentInstructionsEngine::new(
            ws_root.clone(),
            HARNESS_INSTRUCTIONS_DEFAULT_MAX_BYTES,
            engine.user_home(),
        );
        let preloaded: Vec<LoadedInstructionFile> = instr_engine.preload(&ws_root);
        let instr_block: String = AgentInstructionsEngine::format_preload_block(&preloaded);
        if !instr_block.is_empty() {
            volatile_parts.push(instr_block);
        }
    }
    (primary_system, volatile_parts.join("\n\n"), env_block)
}

/// Composes leading `System` messages directly from an already-frozen [`FrozenPromptSnapshot`] with zero filesystem scans or mutation.
///
/// # Arguments
///
/// - `&FrozenPromptSnapshot` - Frozen per-session prompt snapshot.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Ordered leading `System` messages (`Block 0`, plus `Block 1` when non-empty).
#[must_use]
pub(crate) fn compose_system_context_from_snapshot(
    snapshot: &FrozenPromptSnapshot,
) -> Vec<LlmChatMessage> {
    let mut messages: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::System,
        snapshot.get_primary_system().clone(),
    )];
    if !snapshot.get_frozen_context_system().trim().is_empty() {
        messages.push(LlmChatMessage::new(
            LlmMessageRole::System,
            snapshot.get_frozen_context_system().clone(),
        ));
    }
    messages
}

/// Returns the default expanded tool domains passed into `filter_tools_for_turn_at_depth` (empty so extended domains defer via `tool_search` and `mcp_invoke`).
///
/// # Returns
///
/// - `Vec<ToolDomain>` - Empty default expanded domain list.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn default_expanded_tool_domains() -> Vec<ToolDomain> {
    Vec::new()
}

/// Selects tool schemas for `role` at depth `0`, partitioning `(emitted_schemas, deferred_schemas, full_catalog_schemas, saved_schema_tokens)`.
///
/// # Arguments
///
/// - `&[PluginToolSpec]` - Active plugin tool specifications.
/// - `AgentCoordinationRole` - Active coordination role governing tool filtering.
/// - `&[ToolDomain]` - Expanded tool domains.
///
/// # Returns
///
/// - `(Vec<Value>, Vec<Value>, Vec<Value>, u64)` - Emitted schemas, deferred schemas, full canonical catalog, and estimated saved schema tokens.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn select_canonical_tool_schemas(
    plugin_tools: &[PluginToolSpec],
    role: AgentCoordinationRole,
    expanded_domains: &[ToolDomain],
) -> (Vec<Value>, Vec<Value>, Vec<Value>, u64) {
    let full_tools: Vec<Value> = build_agent_tool_schemas_with_coordination(plugin_tools);
    let filter_out: ToolFilterOutcome =
        filter_tools_for_turn_at_depth(&full_tools, role, 0, "", expanded_domains, plugin_tools);
    let mut emitted: Vec<Value> = filter_out.get_tools().clone();
    if expanded_domains.is_empty() {
        sort_tool_schemas_canonical(&mut emitted);
    }
    let emitted_names: HashSet<String> = emitted
        .iter()
        .filter_map(|schema: &Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .map(str::to_string)
        })
        .collect();
    let deferred: Vec<Value> = full_tools
        .iter()
        .filter(|schema: &&Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .is_none_or(|name: &str| !emitted_names.contains(name))
        })
        .cloned()
        .collect();
    (
        emitted,
        deferred,
        full_tools,
        filter_out.get_saved_schema_tokens(),
    )
}

/// Strips any transient real-time voice-call system directive from `custom_system_persona` so voice-call turns never trigger false-positive persona drift.
///
/// # Arguments
///
/// - `Option<&str>` - Raw optional custom system persona string.
///
/// # Returns
///
/// - `&str` - Trimmed persistent user persona without transient voice-call directives.
#[must_use]
fn normalize_persona_for_prompt_fingerprint(custom_system_persona: Option<&str>) -> &str {
    let trimmed: &str = custom_system_persona.unwrap_or("").trim();
    if trimmed.is_empty() || trimmed.starts_with(VOICE_CALL_FAST_SYSTEM_DIRECTIVE_PREFIX) {
        return "";
    }
    match trimmed.find(VOICE_CALL_FAST_SYSTEM_DIRECTIVE_PREFIX) {
        Some(idx) => trimmed[..idx].trim_end(),
        None => trimmed,
    }
}

/// Computes deterministic 64-bit FNV-1a [`PromptRefreshFingerprints`] across all prompt-affecting runtime sources.
///
/// # Arguments
///
/// - `&ProgressiveContextState` - Live progressive skills and MCP server state.
/// - `&[PluginToolSpec]` - Live active plugin tool specs.
/// - `Option<&str>` - Optional custom system persona.
/// - `&str` - Static runtime environment block.
/// - `PermissionMode` - Active permission mode.
/// - `&VisionSessionPermissions` - Active live vision permission flags.
/// - `(&str, &str)` - Optional `(memory_header, roles_digest)` extra context slices.
///
/// # Returns
///
/// - `PromptRefreshFingerprints` - Per-category FNV-1a digests.
#[must_use]
pub(crate) fn compute_prompt_refresh_fingerprints(
    prog: &ProgressiveContextState,
    plugin_tools: &[PluginToolSpec],
    custom_system_persona: Option<&str>,
    env_block: &str,
    perm_mode: PermissionMode,
    vision_perms: &VisionSessionPermissions,
    extras: (&str, &str),
) -> PromptRefreshFingerprints {
    let (memory_header, roles_digest): (&str, &str) = extras;
    let mut skills_hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut discovered_sorted: Vec<&SkillMetadata> = prog.get_discovered().iter().collect();
    discovered_sorted
        .sort_by(|lhs: &&SkillMetadata, rhs: &&SkillMetadata| lhs.get_id().cmp(rhs.get_id()));
    for meta in discovered_sorted.into_iter() {
        skills_hash = fnv1a_update(skills_hash, meta.get_id().as_bytes());
        skills_hash = fnv1a_update(skills_hash, CACHE_KEY_SEP_UNIT);
        skills_hash = fnv1a_update(skills_hash, meta.get_vendor().display_name().as_bytes());
        skills_hash = fnv1a_update(skills_hash, CACHE_KEY_SEP_UNIT);
        skills_hash = fnv1a_update(skills_hash, meta.get_description().as_bytes());
        skills_hash = fnv1a_update(skills_hash, CACHE_KEY_SEP_UNIT);
        let raw_entry: &str = meta.get_entry_path().as_str();
        let norm_entry: String = if raw_entry.is_empty() {
            String::new()
        } else {
            canonicalize_with_leaf(Path::new(raw_entry), Path::new(""))
                .map(|p: PathBuf| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_: String| raw_entry.to_string())
        };
        skills_hash = fnv1a_update(skills_hash, norm_entry.as_bytes());
        skills_hash = fnv1a_update(skills_hash, &[u8::from(meta.get_pinned())]);
        skills_hash = fnv1a_update(skills_hash, CACHE_KEY_SEP_RECORD);
    }
    let mut mcp_hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mcp_sorted: Vec<&DiscoveredMcpServer> = prog.get_mcp_servers().iter().collect();
    mcp_sorted.sort_by(|lhs: &&DiscoveredMcpServer, rhs: &&DiscoveredMcpServer| {
        lhs.get_name().cmp(rhs.get_name())
    });
    for srv in mcp_sorted.into_iter() {
        mcp_hash = fnv1a_update(mcp_hash, srv.get_name().as_bytes());
        mcp_hash = fnv1a_update(mcp_hash, CACHE_KEY_SEP_UNIT);
        mcp_hash = fnv1a_update(mcp_hash, srv.get_transport().as_bytes());
        mcp_hash = fnv1a_update(mcp_hash, CACHE_KEY_SEP_UNIT);
        mcp_hash = fnv1a_update(mcp_hash, srv.get_command_or_url().as_bytes());
        mcp_hash = fnv1a_update(mcp_hash, &[u8::from(srv.get_disabled())]);
        for arg in srv.get_args().iter() {
            mcp_hash = fnv1a_update(mcp_hash, CACHE_KEY_SEP_UNIT);
            mcp_hash = fnv1a_update(mcp_hash, arg.as_bytes());
        }
        mcp_hash = fnv1a_update(mcp_hash, CACHE_KEY_SEP_RECORD);
    }
    let mut plugins_hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut tools_sorted: Vec<&PluginToolSpec> = plugin_tools.iter().collect();
    tools_sorted
        .sort_by(|lhs: &&PluginToolSpec, rhs: &&PluginToolSpec| lhs.get_name().cmp(rhs.get_name()));
    for spec in tools_sorted.into_iter() {
        plugins_hash = fnv1a_update(plugins_hash, spec.get_name().trim().as_bytes());
        plugins_hash = fnv1a_update(plugins_hash, CACHE_KEY_SEP_UNIT);
        plugins_hash = fnv1a_update(plugins_hash, spec.get_description().as_bytes());
        plugins_hash = fnv1a_update(plugins_hash, CACHE_KEY_SEP_UNIT);
        plugins_hash = fnv1a_update(plugins_hash, spec.get_parameters_schema_json().as_bytes());
        plugins_hash = fnv1a_update(plugins_hash, CACHE_KEY_SEP_RECORD);
    }
    let normalized_persona: &str = normalize_persona_for_prompt_fingerprint(custom_system_persona);
    let persona_hash: u64 = fnv1a_update(0xcbf2_9ce4_8422_2325, normalized_persona.as_bytes());
    let environment_hash: u64 = fnv1a_update(0xcbf2_9ce4_8422_2325, env_block.as_bytes());
    let permissions_hash: u64 =
        fnv1a_update(0xcbf2_9ce4_8422_2325, perm_mode.display_label().as_bytes());
    let mut vision_hash: u64 = 0xcbf2_9ce4_8422_2325;
    let facing_byte: u8 = match vision_perms.get_camera_facing() {
        CameraFacing::Front => 1,
        CameraFacing::Back => 2,
    };
    vision_hash = fnv1a_update(
        vision_hash,
        &[
            u8::from(vision_perms.get_screen_share_enabled()),
            u8::from(vision_perms.get_camera_enabled()),
            facing_byte,
        ],
    );
    let memory_hash: u64 = fnv1a_update(0xcbf2_9ce4_8422_2325, memory_header.as_bytes());
    let roles_hash: u64 = fnv1a_update(0xcbf2_9ce4_8422_2325, roles_digest.as_bytes());
    let mut fp: PromptRefreshFingerprints = PromptRefreshFingerprints::default();
    let _: &mut PromptRefreshFingerprints = fp
        .set_skills_hash(skills_hash)
        .set_mcp_hash(mcp_hash)
        .set_plugins_hash(plugins_hash)
        .set_persona_hash(persona_hash)
        .set_environment_hash(environment_hash)
        .set_permissions_hash(permissions_hash)
        .set_vision_hash(vision_hash)
        .set_memory_hash(memory_hash)
        .set_roles_hash(roles_hash);
    fp
}

/// Computes a combined 64-bit FNV-1a digest over `fp`, `tool_names`, and `skill_ids`.
///
/// # Arguments
///
/// - `&PromptRefreshFingerprints` - Per-category fingerprints.
/// - `&BTreeSet<String>` - Sorted live callable tool names.
/// - `&BTreeSet<String>` - Sorted live discovered external skill IDs.
///
/// # Returns
///
/// - `u64` - Combined digest identifying the live prompt state.
#[must_use]
fn compute_live_prompt_digest(
    fp: &PromptRefreshFingerprints,
    tool_names: &BTreeSet<String>,
    skill_ids: &BTreeSet<String>,
) -> u64 {
    let mut hash: u64 = fnv1a_update(0xcbf2_9ce4_8422_2325, &fp.digest().to_le_bytes());
    hash = fnv1a_update(hash, CACHE_KEY_SEP_RECORD);
    for name in tool_names.iter() {
        hash = fnv1a_update(hash, name.as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
    }
    hash = fnv1a_update(hash, CACHE_KEY_SEP_RECORD);
    for sid in skill_ids.iter() {
        hash = fnv1a_update(hash, sid.as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
    }
    hash
}

/// Collects sorted canonical tool names from emitted tool schemas and active plugin specs.
///
/// # Arguments
///
/// - `&[Value]` - Emitted OpenAI-style function tool schemas.
/// - `&[PluginToolSpec]` - Active plugin tool specs.
///
/// # Returns
///
/// - `BTreeSet<String>` - Sorted unique tool name set.
#[must_use]
fn collect_tool_name_set(schemas: &[Value], plugin_tools: &[PluginToolSpec]) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for schema in schemas.iter() {
        if let Some(name) = schema
            .pointer(JPTR_FUNCTION_NAME)
            .and_then(|v: &Value| v.as_str())
        {
            let trimmed: &str = name.trim();
            if !trimmed.is_empty() {
                let _: bool = names.insert(trimmed.to_string());
            }
        }
    }
    for spec in plugin_tools.iter() {
        let trimmed: &str = spec.get_name().trim();
        if !trimmed.is_empty() {
            let _: bool = names.insert(trimmed.to_string());
        }
    }
    names
}

/// Captures live prompt-affecting fingerprints, tool names, skill IDs, and combined digest without performing a filesystem scan.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&ProgressiveContextState` - Current live progressive disclosure snapshot.
/// - `&[PluginToolSpec]` - Live active plugin tool specs.
/// - `Option<&str>` - Optional custom system persona.
/// - `AgentCoordinationRole` - Active coordination role.
///
/// # Returns
///
/// - `LivePromptStateTuple` - `(fingerprints, live_tool_names, live_skill_ids, live_digest)`.
#[must_use]
pub(crate) fn snapshot_live_prompt_state(
    engine: &AgentRuntimeEngine,
    prog: &ProgressiveContextState,
    plugin_tools: &[PluginToolSpec],
    custom_system_persona: Option<&str>,
    role: AgentCoordinationRole,
) -> LivePromptStateTuple {
    let env_block: String = build_static_system_environment_block(engine);
    let perm_mode: PermissionMode = engine.device_info().get_permission_mode();
    let vision_perms: VisionSessionPermissions = engine.vision_permissions();
    let role_tag: &str = perm_mode.display_label();
    let fp: PromptRefreshFingerprints = compute_prompt_refresh_fingerprints(
        prog,
        plugin_tools,
        custom_system_persona,
        &env_block,
        perm_mode,
        &vision_perms,
        ("", role_tag),
    );
    #[cfg(not(target_arch = "wasm32"))]
    let catalog_schemas: Vec<Value> = {
        let expanded: Vec<ToolDomain> = default_expanded_tool_domains();
        let (_, _, full_catalog, _): (Vec<Value>, Vec<Value>, Vec<Value>, u64) =
            select_canonical_tool_schemas(plugin_tools, role, &expanded);
        full_catalog
    };
    #[cfg(target_arch = "wasm32")]
    let catalog_schemas: Vec<Value> = {
        let _: AgentCoordinationRole = role;
        let mut schemas: Vec<Value> = build_web_client_safe_tool_schemas();
        sort_tool_schemas_canonical(&mut schemas);
        schemas
    };
    let tool_names: BTreeSet<String> = collect_tool_name_set(&catalog_schemas, plugin_tools);
    let skill_ids: BTreeSet<String> = prog
        .get_discovered()
        .iter()
        .map(|meta: &SkillMetadata| meta.get_id().clone())
        .collect();
    let digest: u64 = compute_live_prompt_digest(&fp, &tool_names, &skill_ids);
    (fp, tool_names, skill_ids, digest)
}

/// Builds a canonically sorted [`FrozenPromptSnapshot`] for a compaction window, scanning fresh progressive rules/skills from `engine`.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&[PluginToolSpec]` - Live active plugin tool specs.
/// - `Option<&str>` - Optional custom system persona.
/// - `AgentCoordinationRole` - Active coordination role.
/// - `(u64, u64, bool, u64)` - Tuple `(context_window_tokens, prompt_epoch, is_pending_freeze, now_epoch_ms)`.
///
/// # Returns
///
/// - `FrozenPromptSnapshot` - Complete immutable prompt snapshot with FNV-1a prefix fingerprint.
#[must_use]
pub(crate) fn build_frozen_prompt_snapshot(
    engine: &AgentRuntimeEngine,
    plugin_tools: &[PluginToolSpec],
    custom_system_persona: Option<&str>,
    role: AgentCoordinationRole,
    window_opts: (u64, u64, bool, u64),
) -> FrozenPromptSnapshot {
    let (context_window_tokens, prompt_epoch, is_pending_freeze, now_epoch_ms): (
        u64,
        u64,
        bool,
        u64,
    ) = window_opts;
    let prog: ProgressiveContextState =
        match engine.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
            workspace_root: None,
        }) {
            AgentRpcResponse::ProgressiveState(state) => state,
            _ => engine.progressive_snapshot(),
        };
    let (primary_system, frozen_context_system, env_block): (String, String, String) =
        compose_system_prompt_parts(engine, &prog, custom_system_persona, context_window_tokens);
    let perm_mode: PermissionMode = engine.device_info().get_permission_mode();
    let vision_perms: VisionSessionPermissions = engine.vision_permissions();
    let role_tag: &str = perm_mode.display_label();
    let fingerprints: PromptRefreshFingerprints = compute_prompt_refresh_fingerprints(
        &prog,
        plugin_tools,
        custom_system_persona,
        &env_block,
        perm_mode,
        &vision_perms,
        ("", role_tag),
    );
    #[cfg(not(target_arch = "wasm32"))]
    let (frozen_context_system, frozen_tool_schemas, frozen_catalog_schemas): (
        String,
        Vec<Value>,
        Vec<Value>,
    ) = {
        let mut frozen_context_system: String = frozen_context_system;
        let expanded: Vec<ToolDomain> = default_expanded_tool_domains();
        let (emitted, deferred, full_catalog, _): (Vec<Value>, Vec<Value>, Vec<Value>, u64) =
            select_canonical_tool_schemas(plugin_tools, role, &expanded);
        if !deferred.is_empty() {
            let catalog_block: String =
                build_frozen_tool_catalog(&deferred, plugin_tools, DEFERRED_CATALOG_MAX_TOKENS);
            if !catalog_block.trim().is_empty() {
                if !frozen_context_system.is_empty() {
                    frozen_context_system.push_str("\n\n");
                }
                frozen_context_system.push_str(&catalog_block);
            }
        }
        (frozen_context_system, emitted, full_catalog)
    };
    #[cfg(target_arch = "wasm32")]
    let (frozen_tool_schemas, frozen_catalog_schemas): (Vec<Value>, Vec<Value>) = {
        let _: AgentCoordinationRole = role;
        let mut schemas: Vec<Value> = build_web_client_safe_tool_schemas();
        sort_tool_schemas_canonical(&mut schemas);
        let full: Vec<Value> = schemas.clone();
        (schemas, full)
    };
    let frozen_tool_names: BTreeSet<String> =
        collect_tool_name_set(&frozen_catalog_schemas, plugin_tools);
    let frozen_skill_ids: BTreeSet<String> = prog
        .get_discovered()
        .iter()
        .map(|meta: &SkillMetadata| meta.get_id().clone())
        .collect();
    let mut prefix_hash: u64 = 0xcbf2_9ce4_8422_2325;
    prefix_hash = fnv1a_update(prefix_hash, primary_system.as_bytes());
    prefix_hash = fnv1a_update(prefix_hash, CACHE_KEY_SEP_RECORD);
    prefix_hash = fnv1a_update(prefix_hash, frozen_context_system.as_bytes());
    prefix_hash = fnv1a_update(prefix_hash, CACHE_KEY_SEP_RECORD);
    for schema in frozen_tool_schemas.iter() {
        let encoded: String = to_string(schema).unwrap_or_default();
        prefix_hash = fnv1a_update(prefix_hash, encoded.as_bytes());
        prefix_hash = fnv1a_update(prefix_hash, CACHE_KEY_SEP_UNIT);
    }
    let mut snap: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let _: &mut FrozenPromptSnapshot = snap
        .set_prompt_epoch(prompt_epoch.max(1))
        .set_frozen_at_epoch_ms(now_epoch_ms)
        .set_prefix_fingerprint(prefix_hash)
        .set_is_pending_freeze(is_pending_freeze)
        .set_primary_system(primary_system)
        .set_frozen_context_system(frozen_context_system)
        .set_frozen_tool_schemas(frozen_tool_schemas)
        .set_frozen_catalog_schemas(frozen_catalog_schemas)
        .set_frozen_tool_names(frozen_tool_names)
        .set_frozen_skill_ids(frozen_skill_ids)
        .set_fingerprints(fingerprints);
    snap
}

/// Composes the immutable static Block 0 execution system prompt (execution contract, deterministic runtime environment, workspace root, optional user persona) and a separate trailing volatile `System` block for runtime permission mode, live vision toggles, and progressive Tier 0/1 skills.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine supplying workspace root, device platform, permission mode, live vision permissions, and progressive skill metadata.
/// - `Option<&str>` - Optional user-authored custom system persona (`UserPreferences::custom_system_persona`).
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Leading immutable Block 0 `System` message followed by a trailing volatile runtime `System` message so Block 0 KV cache is never invalidated by runtime state toggles.
#[must_use]
pub(crate) fn compose_system_context_messages(
    engine: &AgentRuntimeEngine,
    custom_system_persona: Option<&str>,
) -> Vec<LlmChatMessage> {
    let prog: ProgressiveContextState =
        match engine.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
            workspace_root: None,
        }) {
            AgentRpcResponse::ProgressiveState(state) => state,
            _ => ProgressiveContextState::default(),
        };
    let (primary_system, context_system, _): (String, String, String) = compose_system_prompt_parts(
        engine,
        &prog,
        custom_system_persona,
        DEFAULT_SKILL_CATALOG_WINDOW_TOKENS,
    );
    let mut messages: Vec<LlmChatMessage> =
        vec![LlmChatMessage::new(LlmMessageRole::System, primary_system)];
    if !context_system.is_empty() {
        messages.push(LlmChatMessage::new(LlmMessageRole::System, context_system));
    }
    messages
}

/// Returns `true` when an assistant reply with zero tool calls looks like prospective plan-only narration rather than a completed answer or clarifying question.
///
/// # Arguments
///
/// - `&str` - Non-tool assistant text emitted in the current step.
/// - `usize` - Total count of tool calls already executed during this turn.
/// - `&TaskCharter` - Active thread mission charter checked for remaining incomplete milestones.
///
/// # Returns
///
/// - `bool` - `true` when the auto-continuation guard should nudge the model to execute tools immediately.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn looks_like_premature_plan_narration(
    text: &str,
    total_tools: usize,
    charter: &TaskCharter,
) -> bool {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.ends_with('?') || trimmed.ends_with('？') {
        return false;
    }
    let has_open_milestones: bool = charter.has_incomplete_milestones();
    let lower: String = trimmed.to_lowercase();
    if PREMATURE_BLOCKER_MARKERS
        .iter()
        .any(|marker: &&str| lower.contains(*marker))
    {
        return false;
    }
    if !has_open_milestones
        && (PREMATURE_COMPLETION_MARKERS
            .iter()
            .any(|marker: &&str| lower.contains(*marker))
            || PREMATURE_POLITE_CLOSING_MARKERS
                .iter()
                .any(|marker: &&str| lower.contains(*marker)))
    {
        return false;
    }
    let matches_prospective: fn(&str) -> bool = |candidate: &str| -> bool {
        PREMATURE_PROSPECTIVE_MARKERS
            .iter()
            .any(|marker: &&str| candidate.contains(*marker))
    };
    let last_line: &str = lower
        .lines()
        .rev()
        .map(str::trim)
        .find(|line: &&str| !line.is_empty())
        .unwrap_or("");
    let ends_pending_punct: bool = last_line.ends_with(':')
        || last_line.ends_with('：')
        || last_line.ends_with("...")
        || last_line.ends_with('…');
    let char_count: usize = trimmed.chars().count();
    if total_tools > 0 && !has_open_milestones {
        let matches_midtask: bool = PREMATURE_MIDTASK_MARKERS
            .iter()
            .any(|marker: &&str| lower.contains(*marker));
        if char_count <= PREMATURE_MIDTASK_MAX_CHARS && matches_midtask {
            return true;
        }
        return ends_pending_punct && matches_prospective(last_line);
    }
    if char_count <= PREMATURE_NARRATION_MAX_CHARS && matches_prospective(&lower) {
        return true;
    }
    ends_pending_punct && matches_prospective(last_line)
}

/// Ensures every `tool_call_id` on a trailing `Assistant(tool_calls)` message has a matching, deduplicated, and identically ordered `Tool` result message.
///
/// # Arguments
///
/// - `&mut Vec<LlmChatMessage>` - Mutable conversation message sequence ending with an `Assistant` tool-call turn and its trailing `Tool` results.
pub(crate) fn ensure_complete_trailing_tool_results(convo: &mut Vec<LlmChatMessage>) {
    let tool_start: usize = convo
        .iter()
        .rposition(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::Tool)
        .map(|idx: usize| idx + 1)
        .unwrap_or(0);
    if tool_start == 0 {
        return;
    }
    let assistant_idx: usize = tool_start - 1;
    if convo[assistant_idx].get_role() != LlmMessageRole::Assistant {
        return;
    }
    let expected_calls: Vec<(String, String)> = convo[assistant_idx]
        .get_tool_calls()
        .iter()
        .map(|tc: &LlmToolCall| (tc.get_call_id().clone(), tc.get_name().clone()))
        .collect();
    if expected_calls.is_empty() {
        return;
    }
    let existing_tools: Vec<LlmChatMessage> = convo.split_off(tool_start);
    let mut by_id: HashMap<String, LlmChatMessage> = HashMap::with_capacity(existing_tools.len());
    for msg in existing_tools.into_iter() {
        let cid: String = msg.get_tool_call_id().clone();
        if !cid.is_empty() {
            let _: &mut LlmChatMessage = by_id.entry(cid).or_insert(msg);
        }
    }
    for (call_id, tool_name) in expected_calls.into_iter() {
        if let Some(found) = by_id.remove(&call_id) {
            convo.push(found);
        } else {
            let mut fallback: LlmChatMessage = LlmChatMessage::new(
                LlmMessageRole::Tool,
                format_tool_error_json(ERR_TOOL_CANCELLED_CODE, MSG_TOOL_CANCELLED_BEFORE_EXEC),
            );
            fallback.set_tool_call_id(call_id);
            fallback.set_tool_name(tool_name);
            convo.push(fallback);
        }
    }
}

/// Returns `true` when `tool_name` identifies one of the built-in runtime workspace tools.
///
/// # Arguments
///
/// - `&str` - Tool identifier requested by the model.
///
/// # Returns
///
/// - `bool` - `true` for core runtime workspace tools, `false` for client-control, plugin, or unknown tools.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn is_builtin_runtime_tool(tool_name: &str) -> bool {
    matches!(
        tool_name,
        TOOL_LIST_DIRECTORY
            | TOOL_READ_FILE
            | TOOL_EDIT_FILE
            | TOOL_WRITE_FILE
            | TOOL_SEARCH_FILES
            | TOOL_RUN_COMMAND
            | TOOL_GIT_CLONE
            | TOOL_LOAD_SKILL
            | TOOL_RENDER_EUV_UI
            | TOOL_GET_DYNAMIC_UI_STATE
            | TOOL_GET_DYNAMIC_UI_EVENTS
            | TOOL_RUN_DYNAMIC_LOGIC
            | TOOL_UPDATE_TASK_CHARTER
            | TOOL_EXPAND_TOOLSET
            | TOOL_TOOL_SEARCH
            | TOOL_MCP_INVOKE
            | TOOL_TRANSCRIPT_SEARCH
            | TOOL_TRANSCRIPT_READ
            | HARNESS_TOOL_TODO_WRITE
            | HARNESS_TOOL_SPAWN_SUBAGENT
            | HARNESS_TOOL_FORK_SUBAGENT
            | HARNESS_TOOL_SUBAGENT_REPORT
    ) || is_a2a_tool_name(tool_name)
        || is_omni_tool_name(tool_name)
        || is_vision_tool_name(tool_name)
}

/// Classifies an agent tool invocation into `(category, source_label, display_name)` distinguishing skill loads, MCP calls, client-control actions, built-in tools, and plugin tools.
///
/// # Arguments
///
/// - `&str` - Invoked tool function name.
/// - `&str` - Normalized JSON arguments string.
/// - `&[PluginToolSpec]` - Active plugin tool specifications inspected for MCP bridge metadata.
///
/// # Returns
///
/// - `(AgentCallCategory, String, String)` - Resolved `(category, source_label, resolved_name)` tuple.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn classify_agent_call(
    tool_name: &str,
    normalized_args_json: &str,
    plugin_tools: &[PluginToolSpec],
) -> (AgentCallCategory, String, String) {
    if tool_name == TOOL_LOAD_SKILL {
        let skill_id: String = from_str::<Value>(normalized_args_json)
            .ok()
            .and_then(|val: Value| {
                val.get(JKEY_SKILL_ID)
                    .and_then(|v: &Value| v.as_str())
                    .map(|s: &str| s.trim().to_string())
            })
            .filter(|s: &String| !s.is_empty())
            .unwrap_or_else(|| tool_name.to_string());
        return (
            AgentCallCategory::SkillLoad,
            CALL_SOURCE_SKILL.to_string(),
            skill_id,
        );
    }
    if ClientControlAction::is_client_control_tool(tool_name) {
        return (
            AgentCallCategory::ClientControl,
            CALL_SOURCE_CLIENT.to_string(),
            tool_name.to_string(),
        );
    }
    if let Some(spec) = plugin_tools
        .iter()
        .find(|item: &&PluginToolSpec| item.get_name() == tool_name)
    {
        if let Some(DynamicToolTransport::McpBridge { server_name, .. }) = spec.transport_ref() {
            let srv: String = if server_name.trim().is_empty() {
                MCP_SOURCE_FALLBACK_LABEL.to_string()
            } else {
                server_name.trim().to_string()
            };
            return (AgentCallCategory::McpCall, srv, tool_name.to_string());
        }
        return (
            AgentCallCategory::ToolCall,
            CALL_SOURCE_PLUGIN.to_string(),
            tool_name.to_string(),
        );
    }
    if let Some(rest) = tool_name.strip_prefix(MCP_TOOL_PREFIX_DOUBLE) {
        let (srv, resolved): (&str, &str) = match rest.split_once("__") {
            Some((s, t)) if !s.trim().is_empty() && !t.trim().is_empty() => (s.trim(), t.trim()),
            _ => (MCP_SOURCE_FALLBACK_LABEL, rest),
        };
        return (
            AgentCallCategory::McpCall,
            srv.to_string(),
            resolved.to_string(),
        );
    }
    if tool_name == TOOL_MCP_INVOKE {
        if let Ok(parsed) = from_str::<Value>(normalized_args_json)
            && let Some(inner_tool) = parsed
                .get(JKEY_TOOL)
                .or_else(|| parsed.get(JKEY_NAME))
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty() && *s != TOOL_MCP_INVOKE)
        {
            let inner_args_json: String = match parsed.get(JKEY_ARGUMENTS) {
                Some(Value::String(raw)) => raw.clone(),
                Some(other) => to_string(other).unwrap_or_else(|_| LLM_EMPTY_JSON_OBJ.to_string()),
                None => LLM_EMPTY_JSON_OBJ.to_string(),
            };
            return classify_agent_call(inner_tool, &inner_args_json, plugin_tools);
        }
        return (
            AgentCallCategory::ToolCall,
            CALL_SOURCE_BUILTIN.to_string(),
            TOOL_MCP_INVOKE.to_string(),
        );
    }
    if let Some(rest) = tool_name.strip_prefix(MCP_TOOL_PREFIX_SINGLE) {
        let (srv, resolved): (&str, &str) = match rest.split_once('_') {
            Some((s, t)) if !s.trim().is_empty() && !t.trim().is_empty() => (s.trim(), t.trim()),
            _ => (MCP_SOURCE_FALLBACK_LABEL, rest),
        };
        return (
            AgentCallCategory::McpCall,
            srv.to_string(),
            resolved.to_string(),
        );
    }
    if is_a2a_tool_name(tool_name) {
        return (
            AgentCallCategory::ToolCall,
            CALL_SOURCE_A2A.to_string(),
            tool_name.to_string(),
        );
    }
    if is_builtin_runtime_tool(tool_name) {
        return (
            AgentCallCategory::ToolCall,
            CALL_SOURCE_BUILTIN.to_string(),
            tool_name.to_string(),
        );
    }
    (
        AgentCallCategory::ToolCall,
        CALL_SOURCE_PLUGIN.to_string(),
        tool_name.to_string(),
    )
}

/// Extracts a pending HITL approval request from a plugin tool execution result when present.
///
/// # Arguments
///
/// - `&LlmToolCall` - Originating LLM tool invocation.
/// - `&PluginToolCallResult` - Result returned by a plugin tool or external CLI transport.
///
/// # Returns
///
/// - `Option<LlmPendingApproval>` - Populated pending approval when the plugin tool requires user confirmation.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn extract_plugin_pending_approval(
    call: &LlmToolCall,
    plugin_res: &PluginToolCallResult,
) -> Option<LlmPendingApproval> {
    for block in plugin_res.get_blocks().iter() {
        if let DynamicUiBlock::ApprovalGate {
            approval_id,
            command_or_path,
            risk_summary,
            ..
        } = block
            && !approval_id.trim().is_empty()
        {
            let target: String = if command_or_path.trim().is_empty() {
                call.get_name().clone()
            } else {
                command_or_path.clone()
            };
            let reason: String = if risk_summary.trim().is_empty() {
                format!(
                    "Plugin tool `{}` requires permission approval.",
                    call.get_name()
                )
            } else {
                risk_summary.clone()
            };
            let mut approval: LlmPendingApproval =
                LlmPendingApproval::new(approval_id.clone(), target, reason);
            approval.set_tool_call_id(call.get_call_id().clone());
            approval.set_tool_name(call.get_name().clone());
            return Some(approval);
        }
    }
    let parsed: Value = from_str::<Value>(plugin_res.get_output()).ok()?;
    let status_val: &str = parsed
        .get(JKEY_STATUS)
        .or_else(|| parsed.get(JKEY_VERDICT))
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    if status_val != PLUGIN_STATUS_REQUIRES_APPROVAL && status_val != JVAL_REQUIRE_APPROVAL {
        return None;
    }
    let approval_id: &str = parsed
        .get(JKEY_APPROVAL_ID)
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())?;
    let command_or_path: String = parsed
        .get(JKEY_COMMAND)
        .or_else(|| parsed.get(JKEY_PATH))
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| call.get_name().clone());
    let reason: String = parsed
        .get(JKEY_REASON)
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            format!(
                "Plugin tool `{}` requires permission approval.",
                call.get_name()
            )
        });
    let mut approval: LlmPendingApproval =
        LlmPendingApproval::new(approval_id.to_string(), command_or_path, reason);
    approval.set_tool_call_id(call.get_call_id().clone());
    approval.set_tool_name(call.get_name().clone());
    Some(approval)
}

/// Executes a single LLM tool call, supporting built-in `client_*` control actions, active plugin tools, and core runtime tools.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing core workspace tools.
/// - `&LlmToolCall` - Tool invocation emitted by the LLM.
/// - `&mut PluginFn` - Callback resolving and executing active plugin tools.
/// - `Option<&ClientControlHandler>` - Optional host callback executing native `client_*` actions.
///
/// # Returns
///
/// - `(String, bool, Option<LlmPendingApproval>)` - Serialized JSON tool output, mutation flag, and optional pending approval.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn execute_agent_tool_call_with_client_control<PluginFn>(
    engine: &AgentRuntimeEngine,
    call: &LlmToolCall,
    plugin_dispatch: &mut PluginFn,
    client_control: Option<&ClientControlHandler>,
) -> (String, bool, Option<LlmPendingApproval>)
where
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    let (_repaired_val, normalized_args): (Value, String) =
        repair_tool_call_arguments(call.get_name(), call.get_arguments_json());
    if call.get_name() == TOOL_SPEAK_TEXT
        && let Some(handler) = client_control
    {
        let text: String = from_str::<Value>(&normalized_args)
            .ok()
            .and_then(|val: Value| {
                val.get(JKEY_TEXT)
                    .and_then(|v: &Value| v.as_str())
                    .map(|s: &str| s.trim().to_string())
            })
            .unwrap_or_default();
        if !text.is_empty() {
            let output: String = match handler(ClientControlAction::VoiceSpeak { text }) {
                Ok(result_val) => {
                    let payload: Value = json_obj(vec![
                        (JKEY_OK, Value::Bool(true)),
                        (JKEY_RESULT, result_val),
                    ]);
                    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
                }
                Err(err_msg) => format_tool_error_with_hint(
                    call.get_name(),
                    RPC_ERR_EXECUTION_FAILED,
                    &err_msg,
                    HINT_CLIENT_CONTROL_EXEC,
                ),
            };
            return (output, false, None);
        }
    }
    let effective_client_tool: &str = match call.get_name().as_str() {
        TOOL_ALIAS_MEMORY_REMEMBER => TOOL_CLIENT_MEMORY_REMEMBER,
        TOOL_ALIAS_MEMORY_RECALL => TOOL_CLIENT_MEMORY_RECALL,
        TOOL_ALIAS_MEMORY_FORGET => TOOL_CLIENT_MEMORY_FORGET,
        other => other,
    };
    if ClientControlAction::is_client_control_tool(effective_client_tool) {
        let action: ClientControlAction =
            match ClientControlAction::from_tool_call(effective_client_tool, &normalized_args) {
                Ok(parsed) => parsed,
                Err(err_msg) => {
                    return (
                        format_tool_error_with_hint(
                            call.get_name(),
                            RPC_ERR_BAD_REQUEST,
                            &err_msg,
                            HINT_CLIENT_CONTROL_ARGS,
                        ),
                        false,
                        None,
                    );
                }
            };
        let Some(handler) = client_control else {
            if effective_client_tool != call.get_name().as_str() {
                let req: PluginToolCallRequest =
                    PluginToolCallRequest::new(call.get_name().clone(), normalized_args.clone());
                if let Some(plugin_res) = plugin_dispatch(&req) {
                    let pending: Option<LlmPendingApproval> =
                        extract_plugin_pending_approval(call, &plugin_res);
                    let serialized: String =
                        to_string(&plugin_res).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
                    return (serialized, false, pending);
                }
            }
            return (
                format_tool_error_with_hint(
                    call.get_name(),
                    RPC_ERR_EXECUTION_FAILED,
                    ERR_CLIENT_CONTROL_UNAVAILABLE,
                    HINT_CLIENT_CONTROL_UNAVAILABLE,
                ),
                false,
                None,
            );
        };
        let output: String = match handler(action) {
            Ok(result_val) => {
                let payload: Value = json_obj(vec![
                    (JKEY_OK, Value::Bool(true)),
                    (JKEY_RESULT, result_val),
                ]);
                to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
            }
            Err(err_msg) => format_tool_error_with_hint(
                call.get_name(),
                RPC_ERR_EXECUTION_FAILED,
                &err_msg,
                HINT_CLIENT_CONTROL_EXEC,
            ),
        };
        return (output, false, None);
    }
    if !is_builtin_runtime_tool(call.get_name()) {
        let req: PluginToolCallRequest =
            PluginToolCallRequest::new(call.get_name().clone(), normalized_args.clone());
        if let Some(plugin_res) = plugin_dispatch(&req) {
            let pending: Option<LlmPendingApproval> =
                extract_plugin_pending_approval(call, &plugin_res);
            let serialized: String =
                to_string(&plugin_res).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
            return (serialized, false, pending);
        }
    }
    let normalized_call: LlmToolCall = LlmToolCall::new(
        call.get_call_id().clone(),
        call.get_name().clone(),
        normalized_args,
    );
    execute_agent_tool_call(engine, &normalized_call)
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
#[cfg(test)]
#[must_use]
pub(crate) fn execute_agent_tool_call_with_plugin<PluginFn>(
    engine: &AgentRuntimeEngine,
    call: &LlmToolCall,
    plugin_dispatch: &mut PluginFn,
) -> (String, bool, Option<LlmPendingApproval>)
where
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    execute_agent_tool_call_with_client_control(engine, call, plugin_dispatch, None)
}

/// Builds the OpenAI-style function tool schemas for all 24 built-in `client_*` host control capabilities.
///
/// # Returns
///
/// - `Vec<Value>` - JSON tool definitions covering threads, agent-internal schedules, themes, preferences, views, panes, plugins, models, permissions, context, and voice.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_client_control_tool_schemas() -> Vec<Value> {
    vec![
        build_tool_schema(
            TOOL_CLIENT_LIST_THREADS,
            TOOL_DESC_CLIENT_LIST_THREADS,
            Vec::new(),
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_READ_THREAD,
            TOOL_DESC_CLIENT_READ_THREAD,
            vec![
                (JKEY_THREAD_ID, JVAL_STRING, PARAM_DESC_THREAD_ID),
                (JKEY_LAST_N, JVAL_INTEGER, PARAM_DESC_LAST_N),
            ],
            &[JKEY_THREAD_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_TAKEOVER_THREAD,
            TOOL_DESC_CLIENT_TAKEOVER_THREAD,
            vec![
                (JKEY_THREAD_ID, JVAL_STRING, PARAM_DESC_THREAD_ID),
                (
                    JKEY_HANDOFF_MESSAGE,
                    JVAL_STRING,
                    PARAM_DESC_HANDOFF_MESSAGE,
                ),
                (JKEY_SWITCH_VIEW, JVAL_BOOLEAN, PARAM_DESC_SWITCH_VIEW),
            ],
            &[JKEY_THREAD_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_CREATE_THREAD,
            TOOL_DESC_CLIENT_CREATE_THREAD,
            vec![
                (JKEY_TITLE, JVAL_STRING, PARAM_DESC_THREAD_TITLE),
                (
                    JKEY_INITIAL_MESSAGE,
                    JVAL_STRING,
                    PARAM_DESC_INITIAL_MESSAGE,
                ),
                (
                    JKEY_EXECUTION_TARGET,
                    JVAL_STRING,
                    PARAM_DESC_EXECUTION_TARGET,
                ),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_SCHEDULE_LIST,
            TOOL_DESC_CLIENT_SCHEDULE_LIST,
            Vec::new(),
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_SCHEDULE_CREATE,
            TOOL_DESC_CLIENT_SCHEDULE_CREATE,
            vec![
                (JKEY_NAME, JVAL_STRING, PARAM_DESC_TASK_NAME),
                (JKEY_PROMPT, JVAL_STRING, PARAM_DESC_TASK_PROMPT),
                (JKEY_INTERVAL_SECS, JVAL_INTEGER, PARAM_DESC_INTERVAL_SECS),
                (JKEY_ENABLED, JVAL_BOOLEAN, PARAM_DESC_ENABLED),
            ],
            &[JKEY_NAME, JKEY_PROMPT, JKEY_INTERVAL_SECS],
        ),
        build_tool_schema(
            TOOL_CLIENT_SCHEDULE_UPDATE,
            TOOL_DESC_CLIENT_SCHEDULE_UPDATE,
            vec![
                (JKEY_TASK_ID, JVAL_STRING, PARAM_DESC_TASK_ID),
                (JKEY_NAME, JVAL_STRING, PARAM_DESC_TASK_NAME),
                (JKEY_PROMPT, JVAL_STRING, PARAM_DESC_TASK_PROMPT),
                (JKEY_INTERVAL_SECS, JVAL_INTEGER, PARAM_DESC_INTERVAL_SECS),
                (JKEY_ENABLED, JVAL_BOOLEAN, PARAM_DESC_ENABLED),
            ],
            &[JKEY_TASK_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_SCHEDULE_DELETE,
            TOOL_DESC_CLIENT_SCHEDULE_DELETE,
            vec![(JKEY_TASK_ID, JVAL_STRING, PARAM_DESC_TASK_ID)],
            &[JKEY_TASK_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_SCHEDULE_RUN_NOW,
            TOOL_DESC_CLIENT_SCHEDULE_RUN_NOW,
            vec![(JKEY_TASK_ID, JVAL_STRING, PARAM_DESC_TASK_ID)],
            &[JKEY_TASK_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_SET_THEME,
            TOOL_DESC_CLIENT_SET_THEME,
            vec![
                (JKEY_SCHEME, JVAL_STRING, PARAM_DESC_THEME_SCHEME),
                (JKEY_MODE, JVAL_STRING, PARAM_DESC_THEME_MODE),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            TOOL_DESC_CLIENT_UPDATE_PREFERENCES,
            vec![
                (JKEY_DENSITY, JVAL_STRING, PARAM_DESC_DENSITY),
                (JKEY_CORNER_RADIUS, JVAL_STRING, PARAM_DESC_CORNER_RADIUS),
                (JKEY_FONT_SCALE, JVAL_STRING, PARAM_DESC_FONT_SCALE),
                (
                    JKEY_READING_LANE_WIDTH,
                    JVAL_STRING,
                    PARAM_DESC_READING_LANE_WIDTH,
                ),
                (
                    JKEY_SIDEBAR_WIDTH_PX,
                    JVAL_NUMBER,
                    PARAM_DESC_SIDEBAR_WIDTH_PX,
                ),
                (
                    JKEY_AUTO_COMPACT_ENABLED,
                    JVAL_BOOLEAN,
                    PARAM_DESC_AUTO_COMPACT_ENABLED,
                ),
                (
                    JKEY_AUTO_COMPACT_THRESHOLD_PCT,
                    JVAL_INTEGER,
                    PARAM_DESC_AUTO_COMPACT_THRESHOLD_PCT,
                ),
                (
                    JKEY_AUTO_COMPACT_KEEP_RATIO_PCT,
                    JVAL_INTEGER,
                    PARAM_DESC_AUTO_COMPACT_KEEP_RATIO_PCT,
                ),
                (JKEY_MAX_TOOL_CALLS, JVAL_INTEGER, PARAM_DESC_MAX_TOOL_CALLS),
                (
                    JKEY_MAX_SUBAGENTS,
                    JVAL_INTEGER,
                    PARAM_DESC_PREF_MAX_SUBAGENTS,
                ),
                (
                    JKEY_CUSTOM_SYSTEM_PERSONA,
                    JVAL_STRING,
                    PARAM_DESC_CUSTOM_PERSONA,
                ),
                (
                    JKEY_AUTO_HIDE_CHROME_ON_SCROLL,
                    JVAL_BOOLEAN,
                    PARAM_DESC_AUTO_HIDE_CHROME,
                ),
                (JKEY_DESIGN_SCHEME, JVAL_STRING, PARAM_DESC_THEME_SCHEME),
                (JKEY_THEME_MODE, JVAL_STRING, PARAM_DESC_THEME_MODE),
                (JKEY_UI_LOCALE, JVAL_STRING, PARAM_DESC_LOCALE),
                (JKEY_OUTPUT_LEVEL, JVAL_STRING, PARAM_DESC_OUTPUT_LEVEL),
                (JKEY_REDUCED_MOTION, JVAL_BOOLEAN, PARAM_DESC_REDUCED_MOTION),
                (
                    JKEY_SEND_DISPATCH_MODE,
                    JVAL_STRING,
                    PARAM_DESC_SEND_DISPATCH_MODE,
                ),
                (
                    JKEY_DEFAULT_LEFT_PANE_OPEN,
                    JVAL_BOOLEAN,
                    PARAM_DESC_DEFAULT_LEFT_PANE_OPEN,
                ),
                (
                    JKEY_DEFAULT_RIGHT_PANE_OPEN,
                    JVAL_BOOLEAN,
                    PARAM_DESC_DEFAULT_RIGHT_PANE_OPEN,
                ),
                (
                    JKEY_ALLOWED_WORKSPACE_ROOTS,
                    JVAL_ARRAY,
                    PARAM_DESC_ALLOWED_WORKSPACE_ROOTS,
                ),
                (
                    JKEY_SANDBOX_REQUIRE_OS_ISOLATION,
                    JVAL_BOOLEAN,
                    PARAM_DESC_SANDBOX_REQUIRE_OS_ISOLATION,
                ),
                (JKEY_HOT_UPDATE_URL, JVAL_STRING, PARAM_DESC_HOT_UPDATE_URL),
                (
                    JKEY_HOT_UPDATE_PROJECT,
                    JVAL_STRING,
                    PARAM_DESC_HOT_UPDATE_PROJECT,
                ),
                (
                    JKEY_HOT_UPDATE_CHANNEL,
                    JVAL_STRING,
                    PARAM_DESC_HOT_UPDATE_CHANNEL,
                ),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_SWITCH_VIEW,
            TOOL_DESC_CLIENT_SWITCH_VIEW,
            vec![(JKEY_VIEW_ID, JVAL_STRING, PARAM_DESC_VIEW_ID)],
            &[JKEY_VIEW_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_OPEN_FILE,
            TOOL_DESC_CLIENT_OPEN_FILE,
            vec![
                (JKEY_PATH, JVAL_STRING, PARAM_DESC_FILE_PATH),
                (JKEY_MODE, JVAL_STRING, PARAM_DESC_FILE_OPEN_MODE),
            ],
            &[JKEY_PATH],
        ),
        build_tool_schema(
            TOOL_CLIENT_TOGGLE_PANE,
            TOOL_DESC_CLIENT_TOGGLE_PANE,
            vec![
                (JKEY_PANE, JVAL_STRING, PARAM_DESC_PANE),
                (JKEY_OPEN, JVAL_BOOLEAN, PARAM_DESC_PANE_OPEN),
            ],
            &[JKEY_PANE, JKEY_OPEN],
        ),
        build_tool_schema(
            TOOL_CLIENT_LIST_PLUGINS,
            TOOL_DESC_CLIENT_LIST_PLUGINS,
            Vec::new(),
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_TOGGLE_PLUGIN,
            TOOL_DESC_CLIENT_TOGGLE_PLUGIN,
            vec![
                (JKEY_PLUGIN_ID, JVAL_STRING, PARAM_DESC_PLUGIN_ID),
                (JKEY_ENABLED, JVAL_BOOLEAN, PARAM_DESC_ENABLED),
            ],
            &[JKEY_PLUGIN_ID, JKEY_ENABLED],
        ),
        build_tool_schema(
            TOOL_CLIENT_IMPORT_PLUGIN_JSON,
            TOOL_DESC_CLIENT_IMPORT_PLUGIN_JSON,
            vec![(JKEY_MANIFEST_JSON, JVAL_STRING, PARAM_DESC_MANIFEST_JSON)],
            &[JKEY_MANIFEST_JSON],
        ),
        build_tool_schema(
            TOOL_CLIENT_LIST_MODELS,
            TOOL_DESC_CLIENT_LIST_MODELS,
            Vec::new(),
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_SELECT_MODEL,
            TOOL_DESC_CLIENT_SELECT_MODEL,
            vec![(JKEY_PROFILE_ID, JVAL_STRING, PARAM_DESC_PROFILE_ID)],
            &[JKEY_PROFILE_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_SET_PERMISSION_MODE,
            TOOL_DESC_CLIENT_SET_PERMISSION_MODE,
            vec![(JKEY_MODE, JVAL_STRING, PARAM_DESC_PERMISSION_MODE)],
            &[JKEY_MODE],
        ),
        build_tool_schema(
            TOOL_CLIENT_COMPACT_CONTEXT,
            TOOL_DESC_CLIENT_COMPACT_CONTEXT,
            vec![(JKEY_KEEP_RATIO_PCT, JVAL_INTEGER, PARAM_DESC_KEEP_RATIO_PCT)],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_VOICE_SPEAK,
            TOOL_DESC_CLIENT_VOICE_SPEAK,
            vec![(JKEY_TEXT, JVAL_STRING, PARAM_DESC_VOICE_TEXT)],
            &[JKEY_TEXT],
        ),
        build_tool_schema(
            TOOL_CLIENT_VOICE_STOP,
            TOOL_DESC_CLIENT_VOICE_STOP,
            Vec::new(),
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_VOICE_CONFIG,
            TOOL_DESC_CLIENT_VOICE_CONFIG,
            vec![
                (
                    JKEY_ACTIVE_TTS_MODEL_ID,
                    JVAL_STRING,
                    PARAM_DESC_TTS_MODEL_ID,
                ),
                (
                    JKEY_ACTIVE_STT_MODEL_ID,
                    JVAL_STRING,
                    PARAM_DESC_STT_MODEL_ID,
                ),
                (JKEY_TTS_RATE, JVAL_NUMBER, PARAM_DESC_TTS_RATE),
                (JKEY_STT_LANGUAGE, JVAL_STRING, PARAM_DESC_STT_LANGUAGE),
                (JKEY_AUTO_SPEAK_REPLIES, JVAL_BOOLEAN, PARAM_DESC_AUTO_SPEAK),
                (
                    JKEY_AUTO_SUBMIT_DICTATION,
                    JVAL_BOOLEAN,
                    PARAM_DESC_AUTO_SUBMIT_DICTATION,
                ),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_SET_LOCALE,
            TOOL_DESC_CLIENT_SET_LOCALE,
            vec![(JKEY_LOCALE, JVAL_STRING, PARAM_DESC_LOCALE)],
            &[JKEY_LOCALE],
        ),
        build_tool_schema(
            TOOL_CLIENT_EXPORT_THREAD,
            TOOL_DESC_CLIENT_EXPORT_THREAD,
            vec![(JKEY_FORMAT, JVAL_STRING, PARAM_DESC_EXPORT_FORMAT)],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_GET_SNAPSHOT,
            TOOL_DESC_CLIENT_GET_SNAPSHOT,
            vec![],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_MEMORY_REMEMBER,
            TOOL_DESC_CLIENT_MEMORY_REMEMBER,
            vec![
                (
                    JKEY_CONTENT,
                    JVAL_STRING,
                    "Fact, user preference, decision, or playbook to store in long-term memory.",
                ),
                (
                    JKEY_CATEGORY,
                    JVAL_STRING,
                    "Optional category: fact, preference, decision, or playbook.",
                ),
            ],
            &[JKEY_CONTENT],
        ),
        build_tool_schema(
            TOOL_CLIENT_MEMORY_RECALL,
            TOOL_DESC_CLIENT_MEMORY_RECALL,
            vec![(
                JKEY_QUERY,
                JVAL_STRING,
                "Optional search query; omit or pass empty string to return all entries.",
            )],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_MEMORY_FORGET,
            TOOL_DESC_CLIENT_MEMORY_FORGET,
            vec![(
                JKEY_ID,
                JVAL_STRING,
                "Memory entry id to remove, or `all` to clear all entries.",
            )],
            &[JKEY_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_UPSERT_MODEL,
            TOOL_DESC_CLIENT_UPSERT_MODEL,
            vec![
                (
                    JKEY_PROFILE_ID,
                    JVAL_STRING,
                    "Unique model profile identifier.",
                ),
                (
                    JKEY_NAME,
                    JVAL_STRING,
                    "Display name for the model profile.",
                ),
                (
                    JKEY_WIRE_API,
                    JVAL_STRING,
                    "Wire protocol: openai_chat, openai_responses, anthropic, or gemini.",
                ),
                (JKEY_BASE_URL, JVAL_STRING, "Provider base URL."),
                (
                    JKEY_CLIENT_MODEL_ID,
                    JVAL_STRING,
                    "Upstream model identifier.",
                ),
                (
                    JKEY_API_KEY,
                    JVAL_STRING,
                    "Optional API key or {env:VAR} reference.",
                ),
                (
                    JKEY_CONTEXT_WINDOW,
                    JVAL_INTEGER,
                    "Optional context window size in tokens.",
                ),
                (JKEY_REQUEST_PARAMS, JVAL_OBJECT, PARAM_DESC_REQUEST_PARAMS),
                (JKEY_CUSTOM_HEADERS, JVAL_OBJECT, PARAM_DESC_CUSTOM_HEADERS),
                (
                    JKEY_SET_ACTIVE,
                    JVAL_BOOLEAN,
                    "Activate this profile immediately (default true).",
                ),
            ],
            &[JKEY_PROFILE_ID, JKEY_BASE_URL, JKEY_CLIENT_MODEL_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_DELETE_MODEL,
            TOOL_DESC_CLIENT_DELETE_MODEL,
            vec![(JKEY_PROFILE_ID, JVAL_STRING, "Model profile id to remove.")],
            &[JKEY_PROFILE_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_RENAME_THREAD,
            TOOL_DESC_CLIENT_RENAME_THREAD,
            vec![
                (JKEY_THREAD_ID, JVAL_STRING, "Conversation thread id."),
                (JKEY_TITLE, JVAL_STRING, "New display title."),
            ],
            &[JKEY_THREAD_ID, JKEY_TITLE],
        ),
        build_tool_schema(
            TOOL_CLIENT_DELETE_THREAD,
            TOOL_DESC_CLIENT_DELETE_THREAD,
            vec![(
                JKEY_THREAD_ID,
                JVAL_STRING,
                "Conversation thread id to delete.",
            )],
            &[JKEY_THREAD_ID],
        ),
        build_tool_schema(
            TOOL_CLIENT_SET_WORKSPACE,
            TOOL_DESC_CLIENT_SET_WORKSPACE,
            vec![(JKEY_PATH, JVAL_STRING, "Absolute workspace directory path.")],
            &[JKEY_PATH],
        ),
        build_tool_schema(
            TOOL_CLIENT_SET_CHAT_MODE,
            TOOL_DESC_CLIENT_SET_CHAT_MODE,
            vec![
                (
                    JKEY_MODE,
                    JVAL_STRING,
                    "Execution mode: standard, swarm, goal, loop, or plan.",
                ),
                (
                    JKEY_OBJECTIVE,
                    JVAL_STRING,
                    "Optional objective or title for swarm/goal/loop/plan.",
                ),
            ],
            &[JKEY_MODE],
        ),
        build_tool_schema(
            TOOL_CLIENT_UPDATE_CHARTER,
            TOOL_DESC_CLIENT_UPDATE_CHARTER,
            vec![
                (JKEY_GOAL, JVAL_STRING, "Optional replacement goal text."),
                (
                    JKEY_CONSTRAINTS,
                    JVAL_ARRAY,
                    "Optional array of constraint strings.",
                ),
                (
                    JKEY_ACCEPTANCE_CRITERIA,
                    JVAL_ARRAY,
                    "Optional array of acceptance criteria strings.",
                ),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_CLIENT_VOICE_CALL,
            TOOL_DESC_CLIENT_VOICE_CALL,
            vec![
                (JKEY_CLIENT_OP, JVAL_STRING, PARAM_DESC_VOICE_CALL_OP),
                (
                    JKEY_THREAD_ID,
                    JVAL_STRING,
                    "Optional conversation thread identifier.",
                ),
                (
                    JKEY_AUDIO_ROUTE,
                    JVAL_STRING,
                    "Optional audio output route: speaker, earpiece, bluetooth, headphones, or cycle.",
                ),
                (
                    JKEY_ENDPOINTING_MODE,
                    JVAL_STRING,
                    "Optional VAD endpointing profile: turbo, balanced, or relaxed.",
                ),
                (JKEY_CLIENT_MODEL_ID, JVAL_STRING, PARAM_DESC_VOICE_MODEL_ID),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_UPDATE,
            TOOL_DESC_CLIENT_UPDATE,
            vec![
                (
                    JKEY_CLIENT_OP,
                    JVAL_STRING,
                    "Operation: status, check, download, cancel, install, rollback, restore_builtin, or set_auto_install.",
                ),
                (
                    JKEY_UPDATE_KIND,
                    JVAL_STRING,
                    "Optional download artifact kind: wasm or installer.",
                ),
                (
                    JKEY_AUTO_INSTALL,
                    JVAL_BOOLEAN,
                    "Optional auto-install flag for set_auto_install.",
                ),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_SANDBOX,
            TOOL_DESC_CLIENT_SANDBOX,
            vec![
                (
                    JKEY_CLIENT_OP,
                    JVAL_STRING,
                    "Operation: status, set_mode, add_read_path, remove_read_path, add_write_path, remove_write_path, add_denied_path, remove_denied_path, set_network, or clear_audit.",
                ),
                (
                    JKEY_MODE,
                    JVAL_STRING,
                    "Optional sandbox mode: read_only, workspace_write, restricted, full_access, or disabled.",
                ),
                (JKEY_PATH, JVAL_STRING, "Optional filesystem path rule."),
                (
                    JKEY_NETWORK_POLICY,
                    JVAL_STRING,
                    "Optional network policy: deny_all, loopback_only, or allow_all.",
                ),
                (
                    JKEY_CONFIRMED,
                    JVAL_BOOLEAN,
                    "Explicit user confirmation required for full_access or disabled.",
                ),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_PEER_A2A,
            TOOL_DESC_CLIENT_PEER_A2A,
            vec![
                (JKEY_CLIENT_OP, JVAL_STRING, PARAM_DESC_PEER_A2A_OP),
                (
                    JKEY_BIND_ADDR,
                    JVAL_STRING,
                    "Optional host:port bind address.",
                ),
                (JKEY_TOKEN, JVAL_STRING, "Optional shared bearer token."),
                (JKEY_PEER_ID, JVAL_STRING, "Optional peer identifier."),
                (
                    JKEY_PEER_NAME,
                    JVAL_STRING,
                    "Optional A2A peer display name.",
                ),
                (
                    JKEY_PEER_URL,
                    JVAL_STRING,
                    "Optional A2A peer endpoint URL.",
                ),
                (JKEY_URI, JVAL_STRING, PARAM_DESC_PEER_PAIR_URI),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_SESSION_CONTROL,
            TOOL_DESC_CLIENT_SESSION_CONTROL,
            vec![
                (JKEY_CLIENT_OP, JVAL_STRING, PARAM_DESC_SESSION_CONTROL_OP),
                (
                    JKEY_THREAD_ID,
                    JVAL_STRING,
                    "Optional target thread identifier.",
                ),
                (
                    JKEY_MAX_SUBAGENTS,
                    JVAL_INTEGER,
                    "Optional maximum concurrent sub-agent count.",
                ),
                (JKEY_MESSAGE_ID, JVAL_STRING, PARAM_DESC_SESSION_MESSAGE_ID),
                (JKEY_PATH, JVAL_STRING, PARAM_DESC_SESSION_ATTACH_PATH),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_EXTENSIONS,
            TOOL_DESC_CLIENT_EXTENSIONS,
            vec![
                (JKEY_CLIENT_OP, JVAL_STRING, PARAM_DESC_EXTENSIONS_OP),
                (JKEY_ID, JVAL_STRING, PARAM_DESC_EXTENSIONS_ID),
                (JKEY_SIGNAL_SCOPE, JVAL_STRING, PARAM_DESC_EXTENSIONS_SCOPE),
                (JKEY_URL, JVAL_STRING, PARAM_DESC_EXTENSIONS_URL),
                (JKEY_CONTENT, JVAL_STRING, PARAM_DESC_EXTENSIONS_CONTENT),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_UI,
            TOOL_DESC_CLIENT_UI,
            vec![
                (
                    JKEY_CLIENT_OP,
                    JVAL_STRING,
                    "Operation: status, open_settings, close_settings, open_overlay, close_overlay, toggle_overlay, or pop_overlay.",
                ),
                (
                    JKEY_OVERLAY,
                    JVAL_STRING,
                    "Optional overlay target: settings, command_palette, voice_call, code_viewer, export, attach, topology, chart, history_drawer, or files_drawer.",
                ),
                (
                    JKEY_SETTINGS_TAB,
                    JVAL_INTEGER,
                    "Optional 0-based Settings tab index.",
                ),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_SIGNAL_MESH,
            TOOL_DESC_CLIENT_SIGNAL_MESH,
            vec![
                (JKEY_CLIENT_OP, JVAL_STRING, PARAM_DESC_SIGNAL_OP),
                (
                    JKEY_SIGNAL_SERVER_URL,
                    JVAL_STRING,
                    PARAM_DESC_SIGNAL_SERVER_URL,
                ),
                (
                    JKEY_SIGNAL_TOPOLOGY_MODE,
                    JVAL_STRING,
                    PARAM_DESC_SIGNAL_TOPOLOGY_MODE,
                ),
                (
                    JKEY_SIGNAL_NETWORK_NAME,
                    JVAL_STRING,
                    PARAM_DESC_SIGNAL_NETWORK_NAME,
                ),
                (JKEY_SIGNAL_ROLE, JVAL_STRING, PARAM_DESC_SIGNAL_ROLE),
                (
                    JKEY_SIGNAL_MAX_NODES,
                    JVAL_INTEGER,
                    PARAM_DESC_SIGNAL_MAX_NODES,
                ),
                (
                    JKEY_SIGNAL_JOIN_CODE,
                    JVAL_STRING,
                    PARAM_DESC_SIGNAL_JOIN_CODE,
                ),
                (JKEY_SIGNAL_SCOPE, JVAL_STRING, PARAM_DESC_SIGNAL_SCOPE),
                (
                    JKEY_SIGNAL_TARGET_NODE_ID,
                    JVAL_STRING,
                    PARAM_DESC_SIGNAL_TARGET_NODE_ID,
                ),
                (
                    JKEY_SIGNAL_TARGET_ROLE,
                    JVAL_STRING,
                    PARAM_DESC_SIGNAL_TARGET_ROLE,
                ),
                (JKEY_SIGNAL_MESSAGE, JVAL_STRING, PARAM_DESC_SIGNAL_MESSAGE),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_SNAPSHOT,
            TOOL_DESC_CLIENT_SNAPSHOT,
            vec![
                (JKEY_CLIENT_OP, JVAL_STRING, PARAM_DESC_SNAPSHOT_OP),
                (JKEY_LABEL, JVAL_STRING, PARAM_DESC_SNAPSHOT_LABEL),
                (JKEY_SELECTOR, JVAL_STRING, PARAM_DESC_SNAPSHOT_SELECTOR),
            ],
            &[JKEY_CLIENT_OP],
        ),
        build_tool_schema(
            TOOL_CLIENT_MODELS_ADMIN,
            TOOL_DESC_CLIENT_MODELS_ADMIN,
            vec![
                (JKEY_CLIENT_OP, JVAL_STRING, PARAM_DESC_MODELS_ADMIN_OP),
                (
                    JKEY_PROFILE_ID,
                    JVAL_STRING,
                    PARAM_DESC_MODELS_ADMIN_PROFILE_ID,
                ),
            ],
            &[JKEY_CLIENT_OP],
        ),
    ]
}

/// Builds the OpenAI-style function tool schema array exposing core workspace operations and full `client_*` host controls to the LLM.
///
/// # Returns
///
/// - `Vec<Value>` - JSON tool definitions.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_agent_tool_schemas() -> Vec<Value> {
    let mut schemas: Vec<Value> = vec![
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
            vec![
                (JKEY_PATH, JVAL_STRING, PARAM_DESC_FILE_PATH),
                (JKEY_START_LINE, JVAL_INTEGER, PARAM_DESC_START_LINE),
                (JKEY_END_LINE, JVAL_INTEGER, PARAM_DESC_END_LINE),
            ],
            &[JKEY_PATH],
        ),
        build_tool_schema(
            TOOL_EDIT_FILE,
            TOOL_DESC_EDIT_FILE,
            vec![
                (JKEY_PATH, JVAL_STRING, PARAM_DESC_FILE_PATH),
                (JKEY_OLD_TEXT, JVAL_STRING, PARAM_DESC_OLD_TEXT),
                (JKEY_NEW_TEXT, JVAL_STRING, PARAM_DESC_NEW_TEXT),
                (JKEY_REPLACE_ALL, JVAL_BOOLEAN, PARAM_DESC_REPLACE_ALL),
            ],
            &[JKEY_PATH, JKEY_OLD_TEXT, JKEY_NEW_TEXT],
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
            vec![
                (JKEY_QUERY, JVAL_STRING, PARAM_DESC_SEARCH_QUERY),
                (JKEY_PATH, JVAL_STRING, PARAM_DESC_SEARCH_PATH),
                (JKEY_GLOB, JVAL_STRING, PARAM_DESC_SEARCH_GLOB),
                (
                    JKEY_CASE_SENSITIVE,
                    JVAL_BOOLEAN,
                    PARAM_DESC_SEARCH_CASE_SENSITIVE,
                ),
                (JKEY_FILES_ONLY, JVAL_BOOLEAN, PARAM_DESC_SEARCH_FILES_ONLY),
                (
                    JKEY_CONTEXT_LINES,
                    JVAL_INTEGER,
                    PARAM_DESC_SEARCH_CONTEXT_LINES,
                ),
                (
                    JKEY_MAX_RESULTS,
                    JVAL_INTEGER,
                    PARAM_DESC_SEARCH_MAX_RESULTS,
                ),
            ],
            &[JKEY_QUERY],
        ),
        build_tool_schema(
            TOOL_RUN_COMMAND,
            TOOL_DESC_RUN_COMMAND,
            vec![
                (JKEY_COMMAND, JVAL_STRING, PARAM_DESC_SHELL_COMMAND),
                (JKEY_CWD, JVAL_STRING, PARAM_DESC_SHELL_CWD),
            ],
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
        build_tool_schema(
            TOOL_RENDER_EUV_UI,
            TOOL_DESC_RENDER_EUV_UI,
            vec![(JKEY_OPENUI, JVAL_STRING, PARAM_DESC_UI_OPENUI)],
            &[JKEY_OPENUI],
        ),
        build_tool_schema(
            TOOL_GET_DYNAMIC_UI_STATE,
            TOOL_DESC_GET_DYNAMIC_UI_STATE,
            vec![(JKEY_APP_ID, JVAL_STRING, PARAM_DESC_DYN_APP_ID_OPT)],
            &[],
        ),
        build_tool_schema(
            TOOL_GET_DYNAMIC_UI_EVENTS,
            TOOL_DESC_GET_DYNAMIC_UI_EVENTS,
            vec![
                (JKEY_APP_ID, JVAL_STRING, PARAM_DESC_DYN_APP_ID_OPT),
                (JKEY_EVENT_TYPE, JVAL_STRING, PARAM_DESC_DYN_EVENT_TYPE),
                (JKEY_LIMIT, JVAL_NUMBER, PARAM_DESC_DYN_EVENT_LIMIT),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_RUN_DYNAMIC_LOGIC,
            TOOL_DESC_RUN_DYNAMIC_LOGIC,
            vec![
                (JKEY_APP_ID, JVAL_STRING, PARAM_DESC_DYN_APP_ID_OPT),
                (JKEY_HANDLER_ID, JVAL_STRING, PARAM_DESC_DYN_HANDLER_ID),
                (JKEY_OPS, JVAL_ARRAY, PARAM_DESC_DYN_OPS),
                (JKEY_STATE, JVAL_OBJECT, PARAM_DESC_DYN_STATE_OVERLAY),
                (JKEY_LOCALS, JVAL_OBJECT, PARAM_DESC_DYN_LOCALS),
                (JKEY_PERSIST, JVAL_BOOLEAN, PARAM_DESC_DYN_PERSIST),
            ],
            &[],
        ),
        build_tool_schema(
            HARNESS_TOOL_TODO_WRITE,
            TOOL_DESC_TODO_WRITE,
            vec![(HARNESS_JKEY_TODOS, JVAL_ARRAY, PARAM_DESC_TODO_LIST)],
            &[HARNESS_JKEY_TODOS],
        ),
        build_tool_schema(
            HARNESS_TOOL_SPAWN_SUBAGENT,
            TOOL_DESC_SPAWN_SUBAGENT,
            vec![
                (JKEY_TASK, JVAL_STRING, PARAM_DESC_SUBAGENT_TASK),
                (
                    JKEY_MAX_ROUNDS,
                    JVAL_INTEGER,
                    PARAM_DESC_SUBAGENT_MAX_ROUNDS,
                ),
            ],
            &[JKEY_TASK],
        ),
        build_tool_schema(
            HARNESS_TOOL_FORK_SUBAGENT,
            TOOL_DESC_FORK_SUBAGENT,
            vec![
                (JKEY_TASK, JVAL_STRING, PARAM_DESC_SUBAGENT_TASK),
                (
                    JKEY_MAX_ROUNDS,
                    JVAL_INTEGER,
                    PARAM_DESC_SUBAGENT_MAX_ROUNDS,
                ),
            ],
            &[JKEY_TASK],
        ),
        build_tool_schema(
            HARNESS_TOOL_SUBAGENT_REPORT,
            TOOL_DESC_SUBAGENT_REPORT,
            vec![
                (HARNESS_JKEY_STATUS, JVAL_STRING, PARAM_DESC_SUBAGENT_STATUS),
                (
                    HARNESS_JKEY_SUMMARY,
                    JVAL_STRING,
                    PARAM_DESC_SUBAGENT_SUMMARY,
                ),
                (
                    HARNESS_JKEY_ARTIFACTS,
                    JVAL_ARRAY,
                    PARAM_DESC_SUBAGENT_ARTIFACTS,
                ),
            ],
            &[HARNESS_JKEY_STATUS, HARNESS_JKEY_SUMMARY],
        ),
    ];
    schemas.extend(build_omni_tool_schemas());
    schemas.extend(build_a2a_tool_schemas());
    schemas.extend(build_vision_tool_schemas());
    schemas.extend(build_client_control_tool_schemas());
    sort_tool_schemas_canonical(&mut schemas);
    schemas
}

/// Builds the browser-safe client tool schemas (`render_euv_ui` and dynamic UI telemetry/logic tools) available for direct WebAssembly LLM requests without native shell or filesystem access.
///
/// # Returns
///
/// - `Vec<Value>` - Ordered JSON tool definitions executable directly inside the WebAssembly browser runtime.
#[must_use]
pub(crate) fn build_web_client_safe_tool_schemas() -> Vec<Value> {
    vec![
        build_tool_schema(
            TOOL_RENDER_EUV_UI,
            TOOL_DESC_RENDER_EUV_UI,
            vec![(JKEY_OPENUI, JVAL_STRING, PARAM_DESC_UI_OPENUI)],
            &[JKEY_OPENUI],
        ),
        build_tool_schema(
            TOOL_GET_DYNAMIC_UI_STATE,
            TOOL_DESC_GET_DYNAMIC_UI_STATE,
            vec![(JKEY_APP_ID, JVAL_STRING, PARAM_DESC_DYN_APP_ID_OPT)],
            &[],
        ),
        build_tool_schema(
            TOOL_GET_DYNAMIC_UI_EVENTS,
            TOOL_DESC_GET_DYNAMIC_UI_EVENTS,
            vec![
                (JKEY_APP_ID, JVAL_STRING, PARAM_DESC_DYN_APP_ID_OPT),
                (JKEY_EVENT_TYPE, JVAL_STRING, PARAM_DESC_DYN_EVENT_TYPE),
                (JKEY_LIMIT, JVAL_NUMBER, PARAM_DESC_DYN_EVENT_LIMIT),
            ],
            &[],
        ),
        build_tool_schema(
            TOOL_RUN_DYNAMIC_LOGIC,
            TOOL_DESC_RUN_DYNAMIC_LOGIC,
            vec![
                (JKEY_APP_ID, JVAL_STRING, PARAM_DESC_DYN_APP_ID_OPT),
                (JKEY_HANDLER_ID, JVAL_STRING, PARAM_DESC_DYN_HANDLER_ID),
                (JKEY_OPS, JVAL_ARRAY, PARAM_DESC_DYN_OPS),
                (JKEY_STATE, JVAL_OBJECT, PARAM_DESC_DYN_STATE_OVERLAY),
                (JKEY_LOCALS, JVAL_OBJECT, PARAM_DESC_DYN_LOCALS),
                (JKEY_PERSIST, JVAL_BOOLEAN, PARAM_DESC_DYN_PERSIST),
            ],
            &[],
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
pub(crate) fn format_command_outcome_tool_json(outcome: &CommandExecutionOutcome) -> String {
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
pub(crate) fn format_file_write_outcome_tool_json(outcome: &FileWriteOutcome) -> String {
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
pub(crate) fn format_approval_denied_tool_json() -> String {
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
pub(crate) fn format_tool_error_json(code: &str, message: &str) -> String {
    let payload: Value = json_obj(vec![
        (JKEY_OK, Value::Bool(false)),
        (JKEY_VERDICT, jstr(JVAL_ERROR)),
        (JKEY_CODE, jstr(code)),
        (JKEY_ERROR, jstr(message)),
        (JKEY_MESSAGE, jstr(message)),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Formats a self-healing structured tool error with an actionable next-step hint for the LLM.
///
/// # Arguments
///
/// - `&str` - Invoked tool identifier.
/// - `&str` - Machine-readable error code.
/// - `&str` - Human-readable diagnostic error message.
/// - `&str` - Actionable self-healing guidance hint for the model.
///
/// # Returns
///
/// - `String` - Compact JSON string containing `ok`, `verdict`, `tool`, `code`, `error`, `message`, and `hint`.
#[must_use]
pub(crate) fn format_tool_error_with_hint(
    tool_name: &str,
    code: &str,
    error: &str,
    hint: &str,
) -> String {
    let payload: Value = json_obj(vec![
        (JKEY_OK, Value::Bool(false)),
        (JKEY_VERDICT, jstr(JVAL_ERROR)),
        (JKEY_TOOL, jstr(tool_name)),
        (JKEY_CODE, jstr(code)),
        (JKEY_ERROR, jstr(error)),
        (JKEY_MESSAGE, jstr(error)),
        (JKEY_HINT, jstr(hint)),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Spills an oversized raw tool output to a unique temporary recovery file on native hosts so models can inspect dropped sections via `read_file` or `search_files`.
///
/// # Arguments
///
/// - `&str` - Complete untruncated tool result text.
///
/// # Returns
///
/// - `Option<PathBuf>` - Written recovery file path on success, or `None` if filesystem write fails.
#[cfg(not(target_arch = "wasm32"))]
fn spill_oversized_tool_output(raw: &str) -> Option<PathBuf> {
    let spill_dir: PathBuf = env::temp_dir().join(TOOL_OUTPUT_SPILL_DIR_NAME);
    fs::create_dir_all(&spill_dir).ok()?;
    let seq: u64 = TOOL_OUTPUT_SPILL_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = process::id();
    let ts_ms: u64 = current_llm_epoch_ms();
    let file_path: PathBuf = spill_dir.join(format!(
        "{TOOL_OUTPUT_SPILL_PREFIX}{pid}-{ts_ms}-{seq}.{TOOL_OUTPUT_SPILL_EXT}"
    ));
    fs::write(&file_path, raw.as_bytes()).ok()?;
    Some(file_path)
}

/// WebAssembly stub returning `None` for tool output spill-to-disk writes.
///
/// # Arguments
///
/// - `&str` - Ignored raw tool output on WebAssembly.
///
/// # Returns
///
/// - `Option<PathBuf>` - Always `None` on WebAssembly.
#[cfg(target_arch = "wasm32")]
fn spill_oversized_tool_output(_raw: &str) -> Option<PathBuf> {
    None
}

/// Caps oversized tool output using a 60% head + 40% tail budget, spilling the full payload to disk on native hosts with a recovery pointer when `max_chars` meets `TOOL_OUTPUT_SPILL_MIN_BUDGET_CHARS`.
///
/// # Arguments
///
/// - `&str` - Raw tool result text.
/// - `usize` - Maximum character budget to retain.
///
/// # Returns
///
/// - `String` - Original string if within budget, or UTF-8-safe head+tail truncated string with optional spill file recovery pointer.
#[must_use]
pub(crate) fn budget_tool_output(raw: &str, max_chars: usize) -> String {
    let total_chars: usize = raw.chars().count();
    if max_chars == 0 || total_chars <= max_chars {
        return raw.to_string();
    }
    let head_chars: usize = (max_chars.saturating_mul(60) / 100).max(1);
    let tail_chars: usize = max_chars.saturating_sub(head_chars);
    let dropped: usize = total_chars.saturating_sub(head_chars.saturating_add(tail_chars));
    let head_end: usize = raw
        .char_indices()
        .nth(head_chars)
        .map(|(idx, _): (usize, char)| idx)
        .unwrap_or(raw.len());
    let tail_start: usize = if tail_chars == 0 {
        raw.len()
    } else {
        raw.char_indices()
            .nth(total_chars.saturating_sub(tail_chars))
            .map(|(idx, _): (usize, char)| idx)
            .unwrap_or(raw.len())
    };
    let head_slice: &str = &raw[..head_end];
    let tail_slice: &str = &raw[tail_start..];
    let should_spill: bool = max_chars >= TOOL_OUTPUT_SPILL_MIN_BUDGET_CHARS;
    if should_spill && let Some(spill_path) = spill_oversized_tool_output(raw) {
        let path_display: String = spill_path.to_string_lossy().replace('\\', "/");
        format!(
            "{head_slice}\n... [truncated {dropped} chars; full_output_path={path_display}; inspect with read_file start_line/end_line or search_files] ...\n{tail_slice}"
        )
    } else {
        format!("{head_slice}\n... [truncated {dropped} chars] ...\n{tail_slice}")
    }
}

/// Strips accidental surrounding Markdown code fences (` ```json ... ``` `) from raw LLM tool argument text.
///
/// # Arguments
///
/// - `&str` - Raw trimmed argument payload.
///
/// # Returns
///
/// - `String` - Unfenced candidate JSON payload.
#[must_use]
fn strip_markdown_json_fence(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if !trimmed.starts_with(FENCE_JSON_PREFIX) {
        return trimmed.to_string();
    }
    let after_open: &str = trimmed.trim_start_matches(FENCE_JSON_PREFIX);
    let body_start: &str = match after_open.find('\n') {
        Some(nl) => &after_open[nl + 1..],
        None => after_open,
    };
    let without_close: &str = body_start
        .trim_end()
        .strip_suffix(FENCE_JSON_PREFIX)
        .unwrap_or(body_start)
        .trim();
    without_close.to_string()
}

/// Repairs common malformed JSON patterns emitted by LLMs (raw control chars inside strings, trailing commas, missing closing braces/brackets).
///
/// # Arguments
///
/// - `&str` - Candidate JSON payload string.
///
/// # Returns
///
/// - `String` - Structurally repaired JSON string ready for parsing.
#[must_use]
fn repair_json_syntax(raw: &str) -> String {
    let mut escaped: String = String::with_capacity(raw.len() + 16);
    let mut in_string: bool = false;
    let mut prev_escape: bool = false;
    for ch in raw.chars() {
        if in_string {
            if prev_escape {
                escaped.push(ch);
                prev_escape = false;
            } else if ch == '\\' {
                escaped.push(ch);
                prev_escape = true;
            } else if ch == '"' {
                escaped.push(ch);
                in_string = false;
            } else if ch == '\n' {
                escaped.push('\\');
                escaped.push('n');
            } else if ch == '\r' {
                escaped.push('\\');
                escaped.push('r');
            } else if ch == '\t' {
                escaped.push('\\');
                escaped.push('t');
            } else if ch.is_control() {
                escaped.push(' ');
            } else {
                escaped.push(ch);
            }
        } else {
            if ch == '"' {
                in_string = true;
            }
            escaped.push(ch);
        }
    }
    if in_string {
        escaped.push('"');
    }
    let chars: Vec<char> = escaped.chars().collect();
    let mut cleaned: String = String::with_capacity(escaped.len() + 8);
    let mut stack: Vec<char> = Vec::new();
    let mut idx: usize = 0;
    in_string = false;
    prev_escape = false;
    while idx < chars.len() {
        let ch: char = chars[idx];
        if in_string {
            cleaned.push(ch);
            if prev_escape {
                prev_escape = false;
            } else if ch == '\\' {
                prev_escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            idx += 1;
            continue;
        }
        if ch == '"' {
            in_string = true;
            cleaned.push(ch);
            idx += 1;
            continue;
        }
        if ch == ',' {
            let mut look: usize = idx + 1;
            while look < chars.len() && chars[look].is_whitespace() {
                look += 1;
            }
            if look >= chars.len() || chars[look] == '}' || chars[look] == ']' {
                idx += 1;
                continue;
            }
        }
        match ch {
            '{' => stack.push('}'),
            '[' => stack.push(']'),
            '}' | ']' if stack.last().copied() == Some(ch) => {
                let _: Option<char> = stack.pop();
            }
            _ => {}
        }
        cleaned.push(ch);
        idx += 1;
    }
    while let Some(close) = stack.pop() {
        cleaned.push(close);
    }
    cleaned
}

/// Parses a potentially fenced, double-encoded, or slightly malformed JSON string into a [`Value`].
///
/// # Arguments
///
/// - `&str` - Raw JSON text emitted by an LLM.
///
/// # Returns
///
/// - `Option<Value>` - Repaired parsed JSON value when recovery succeeds.
#[must_use]
fn parse_resilient_json_value(raw: &str) -> Option<Value> {
    let unfenced: String = strip_markdown_json_fence(raw);
    if unfenced.is_empty() {
        return Some(Value::Object(Map::new()));
    }
    let mut candidate: Value = match from_str::<Value>(&unfenced) {
        Ok(val) => val,
        Err(_) => {
            let repaired: String = repair_json_syntax(&unfenced);
            from_str::<Value>(&repaired).ok()?
        }
    };
    for _ in 0..2 {
        let Value::String(inner_text) = &candidate else {
            break;
        };
        let inner_unfenced: String = strip_markdown_json_fence(inner_text);
        if let Ok(inner_val) = from_str::<Value>(&inner_unfenced) {
            candidate = inner_val;
        } else {
            let inner_repaired: String = repair_json_syntax(&inner_unfenced);
            if let Ok(inner_val) = from_str::<Value>(&inner_repaired) {
                candidate = inner_val;
            } else {
                break;
            }
        }
    }
    Some(candidate)
}

/// Promotes the first present alias key in `map` to `canonical` when `canonical` is absent.
///
/// # Arguments
///
/// - `&mut Map<String, Value>` - Mutable JSON arguments object.
/// - `&str` - Canonical parameter key name.
/// - `&[&str]` - Ordered alias key names recognized from mainstream LLMs.
///
/// # Returns
///
/// - `bool` - `true` when an alias key was renamed to `canonical`.
fn apply_key_aliases(map: &mut Map<String, Value>, canonical: &str, aliases: &[&str]) -> bool {
    if map.contains_key(canonical) {
        return false;
    }
    for alias in aliases.iter() {
        if let Some(val) = map.remove(*alias) {
            let _: Option<Value> = map.insert(canonical.to_string(), val);
            return true;
        }
    }
    false
}

/// Returns `true` when `tool_name` is a built-in workspace tool accepting a relative `path` parameter.
///
/// # Arguments
///
/// - `&str` - Tool function identifier.
///
/// # Returns
///
/// - `bool` - `true` for built-in workspace file/directory tools.
#[must_use]
pub(crate) fn is_workspace_path_tool(tool_name: &str) -> bool {
    [
        TOOL_LIST_DIRECTORY,
        TOOL_READ_FILE,
        TOOL_EDIT_FILE,
        TOOL_MULTI_EDIT_FILE,
        TOOL_WRITE_FILE,
        TOOL_SEARCH_FILES,
        TOOL_GLOB_FILES,
        TOOL_FILE_OUTLINE,
        TOOL_FILE_STAT,
        TOOL_CREATE_DIRECTORY,
        TOOL_DELETE_FILE,
        TOOL_INSPECT_IMAGE,
    ]
    .contains(&tool_name)
}

/// Repairs malformed LLM tool-call argument JSON, normalizes built-in parameter aliases only, and reports whether a real semantic/syntax repair occurred (ignoring whitespace and key order).
///
/// # Arguments
///
/// - `&str` - Invoked tool name (restricts alias normalization strictly to matching built-in tools).
/// - `&str` - Raw arguments JSON string produced by the model.
///
/// # Returns
///
/// - `(Value, String, bool)` - Repaired JSON object value, compact canonical JSON string, and `true` when syntax recovery or alias rewriting modified the payload.
#[must_use]
pub(crate) fn repair_tool_call_arguments_tracked(
    tool_name: &str,
    raw_args: &str,
) -> (Value, String, bool) {
    let trimmed: &str = raw_args.trim();
    let (strict_obj, parsed_cleanly): (Option<Map<String, Value>>, bool) = if trimmed.is_empty() {
        (Some(Map::new()), true)
    } else {
        match from_str::<Value>(trimmed) {
            Ok(Value::Object(obj)) => (Some(obj), true),
            _ => (None, false),
        }
    };
    let mut map: Map<String, Value> = match strict_obj {
        Some(obj) => obj,
        None => match parse_resilient_json_value(raw_args) {
            Some(Value::Object(obj)) => obj,
            _ => Map::new(),
        },
    };
    let mut was_repaired: bool = !parsed_cleanly;
    if is_workspace_path_tool(tool_name) {
        was_repaired |= apply_key_aliases(&mut map, JKEY_PATH, &ALIAS_PATH_KEYS);
    }
    if tool_name == TOOL_RUN_COMMAND {
        was_repaired |= apply_key_aliases(&mut map, JKEY_COMMAND, &ALIAS_COMMAND_KEYS);
    }
    if tool_name == TOOL_WRITE_FILE {
        was_repaired |= apply_key_aliases(&mut map, JKEY_CONTENT, &ALIAS_CONTENT_KEYS);
    }
    if [TOOL_SEARCH_FILES, TOOL_TOOL_SEARCH, TOOL_TRANSCRIPT_SEARCH].contains(&tool_name) {
        was_repaired |= apply_key_aliases(&mut map, JKEY_QUERY, &ALIAS_QUERY_KEYS);
    }
    if tool_name == TOOL_EDIT_FILE {
        was_repaired |= apply_key_aliases(&mut map, JKEY_OLD_TEXT, &ALIAS_OLD_TEXT_KEYS);
        was_repaired |= apply_key_aliases(&mut map, JKEY_NEW_TEXT, &ALIAS_NEW_TEXT_KEYS);
    }
    let obj_val: Value = Value::Object(map);
    let compact: String = to_string(&obj_val).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
    (obj_val, compact, was_repaired)
}

/// Repairs malformed LLM tool-call argument JSON and normalizes built-in parameter aliases cleanly.
///
/// # Arguments
///
/// - `&str` - Invoked tool name (used to restrict alias normalization to matching built-in tools).
/// - `&str` - Raw arguments JSON string produced by the model.
///
/// # Returns
///
/// - `(Value, String)` - Repaired JSON object value and compact canonical JSON string.
#[must_use]
pub(crate) fn repair_tool_call_arguments(tool_name: &str, raw_args: &str) -> (Value, String) {
    let (obj_val, compact, _): (Value, String, bool) =
        repair_tool_call_arguments_tracked(tool_name, raw_args);
    (obj_val, compact)
}

/// Recovers inline `<tool_call>{ "name": ..., "arguments": ... }</tool_call>` blocks embedded in assistant prose when native tool calls are empty.
///
/// # Arguments
///
/// - `&str` - Assistant response text returned by an open-weight or fallback LLM provider.
///
/// # Returns
///
/// - `(String, Vec<LlmToolCall>)` - Prose with recovered tag blocks removed and ordered recovered [`LlmToolCall`] invocations.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn extract_inline_tool_calls_from_text(text: &str) -> (String, Vec<LlmToolCall>) {
    let mut cleaned: String = String::with_capacity(text.len());
    let mut recovered: Vec<LlmToolCall> = Vec::new();
    let mut cursor: usize = 0;
    while let Some(rel_open) = text[cursor..].find(INLINE_TOOL_CALL_OPEN) {
        let abs_open: usize = cursor + rel_open;
        let body_start: usize = abs_open + INLINE_TOOL_CALL_OPEN.len();
        let Some(rel_close) = text[body_start..].find(INLINE_TOOL_CALL_CLOSE) else {
            break;
        };
        let abs_close: usize = body_start + rel_close;
        let body: &str = text[body_start..abs_close].trim();
        let parsed_call: Option<LlmToolCall> =
            parse_resilient_json_value(body).and_then(|val: Value| {
                let name: String = val
                    .get(JKEY_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .map(str::trim)
                    .filter(|s: &&str| !s.is_empty())?
                    .to_string();
                let args_val: Option<&Value> = val
                    .get(JKEY_ARGUMENTS)
                    .or_else(|| val.get(JKEY_PARAMETERS))
                    .or_else(|| val.get(JKEY_ARGS));
                let args_json: String = match args_val {
                    Some(Value::String(s)) => s.clone(),
                    Some(other) => to_string(other).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
                    None => EMPTY_JSON_OBJ.to_string(),
                };
                let call_id: String = format!("inline-call-{}", recovered.len() + 1);
                Some(LlmToolCall::new(call_id, name, args_json))
            });
        if let Some(call) = parsed_call {
            cleaned.push_str(&text[cursor..abs_open]);
            recovered.push(call);
            cursor = abs_close + INLINE_TOOL_CALL_CLOSE.len();
        } else {
            cleaned.push_str(&text[cursor..abs_close + INLINE_TOOL_CALL_CLOSE.len()]);
            cursor = abs_close + INLINE_TOOL_CALL_CLOSE.len();
        }
    }
    cleaned.push_str(&text[cursor..]);
    (cleaned.trim().to_string(), recovered)
}

/// Locates the closest nearby line window in `haystack` for a missed `edit_file` target string to help the model self-heal.
///
/// # Arguments
///
/// - `&str` - Existing file content.
/// - `&str` - Missing `old_text` substring.
///
/// # Returns
///
/// - `String` - Compact 1-based line preview around the closest matching line (or file head).
#[must_use]
fn find_nearby_line_preview(haystack: &str, needle: &str) -> String {
    let lines: Vec<&str> = haystack.lines().collect();
    if lines.is_empty() {
        return String::new();
    }
    let needle_first: &str = needle
        .lines()
        .map(str::trim)
        .find(|line: &&str| !line.is_empty())
        .unwrap_or(needle.trim());
    let needle_tokens: Vec<&str> = needle_first.split_whitespace().collect();
    let mut best_idx: usize = 0;
    let mut best_score: usize = 0;
    for (idx, line) in lines.iter().enumerate() {
        let trimmed_line: &str = line.trim();
        let score: usize = if !needle_first.is_empty() && trimmed_line.contains(needle_first) {
            1000
        } else {
            needle_tokens
                .iter()
                .filter(|tok: &&&str| !tok.is_empty() && trimmed_line.contains(**tok))
                .count()
        };
        if score > best_score {
            best_score = score;
            best_idx = idx;
        }
    }
    let start: usize = best_idx.saturating_sub(2);
    let end: usize = (best_idx + 3).min(lines.len());
    let mut out: Vec<String> = Vec::with_capacity(end.saturating_sub(start));
    for (offset, line) in lines[start..end].iter().enumerate() {
        out.push(format!("{}: {line}", start + offset + 1));
    }
    out.join("\n")
}

/// Executes the surgical `edit_file` exact search-and-replace tool under active Permission/YOLO policy.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine enforcing workspace bounds and Permission/YOLO policy.
/// - `&Value` - Normalized JSON arguments object.
/// - `&str` - Originating device identifier.
/// - `&LlmToolCall` - Originating LLM tool invocation metadata.
///
/// # Returns
///
/// - `(String, bool, Option<LlmPendingApproval>)` - Serialized JSON tool output, mutation flag, and optional pending approval.
#[must_use]
fn execute_edit_file_tool(
    engine: &AgentRuntimeEngine,
    args: &Value,
    origin: &str,
    call: &LlmToolCall,
) -> (String, bool, Option<LlmPendingApproval>) {
    let path: String = args
        .get(JKEY_PATH)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if path.is_empty() {
        return (
            format_tool_error_with_hint(
                TOOL_EDIT_FILE,
                RPC_ERR_BAD_REQUEST,
                ERR_EDIT_FILE_EMPTY_PATH,
                HINT_EDIT_READ_FIRST,
            ),
            false,
            None,
        );
    }
    let old_text: String = args
        .get(JKEY_OLD_TEXT)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    if old_text.is_empty() {
        return (
            format_tool_error_with_hint(
                TOOL_EDIT_FILE,
                RPC_ERR_BAD_REQUEST,
                ERR_EDIT_FILE_EMPTY_OLD_TEXT,
                HINT_EDIT_READ_FIRST,
            ),
            false,
            None,
        );
    }
    let new_text: String = args
        .get(JKEY_NEW_TEXT)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let replace_all: bool = args
        .get(JKEY_REPLACE_ALL)
        .and_then(|v: &Value| v.as_bool())
        .unwrap_or(false);
    let read_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ReadFile {
        path: path.clone(),
        max_bytes: MAX_EDIT_FILE_BYTES,
    });
    let current_text: String = match read_resp {
        AgentRpcResponse::FilePreview(preview) => {
            if preview.get_truncated() {
                return (
                    format_tool_error_with_hint(
                        TOOL_EDIT_FILE,
                        RPC_ERR_BAD_REQUEST,
                        ERR_EDIT_FILE_TOO_LARGE,
                        HINT_EDIT_FILE_TOO_LARGE,
                    ),
                    false,
                    None,
                );
            }
            preview.get_content().clone()
        }
        AgentRpcResponse::Error { code, message } => {
            return (
                format_tool_error_with_hint(TOOL_EDIT_FILE, &code, &message, HINT_EDIT_READ_FIRST),
                false,
                None,
            );
        }
        _ => {
            return (
                format_tool_error_with_hint(
                    TOOL_EDIT_FILE,
                    RPC_ERR_EXECUTION_FAILED,
                    &format!("failed to read `{path}` before editing"),
                    HINT_EDIT_READ_FIRST,
                ),
                false,
                None,
            );
        }
    };
    let match_offsets: Vec<usize> = current_text
        .match_indices(&old_text)
        .map(|(offset, _): (usize, &str)| offset)
        .collect();
    let match_count: usize = match_offsets.len();
    if match_count == 0 {
        let preview: String = find_nearby_line_preview(&current_text, &old_text);
        let detail: String = if preview.is_empty() {
            format!("`old_text` was not found in `{path}`.")
        } else {
            format!("`old_text` was not found in `{path}`. Nearby lines:\n{preview}")
        };
        return (
            format_tool_error_with_hint(
                TOOL_EDIT_FILE,
                RPC_ERR_BAD_REQUEST,
                &detail,
                HINT_EDIT_NOT_FOUND,
            ),
            false,
            None,
        );
    }
    if match_count > 1 && !replace_all {
        let line_nums: Vec<String> = match_offsets
            .iter()
            .take(8)
            .map(|offset: &usize| {
                let line_no: usize = current_text[..*offset]
                    .bytes()
                    .filter(|b: &u8| *b == b'\n')
                    .count()
                    + 1;
                line_no.to_string()
            })
            .collect();
        let detail: String = format!(
            "`old_text` matched {match_count} locations in `{path}` (lines: {}).",
            line_nums.join(", ")
        );
        return (
            format_tool_error_with_hint(
                TOOL_EDIT_FILE,
                RPC_ERR_BAD_REQUEST,
                &detail,
                HINT_EDIT_AMBIGUOUS,
            ),
            false,
            None,
        );
    }
    let updated_content: String = if replace_all {
        current_text.replace(&old_text, &new_text)
    } else {
        current_text.replacen(&old_text, &new_text, 1)
    };
    let applied_replacements: usize = if replace_all { match_count } else { 1 };
    let write_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::WriteFile {
        path: path.clone(),
        content: updated_content,
        origin_device: origin.to_string(),
    });
    match write_resp {
        AgentRpcResponse::FileWriteResult(res) => {
            let mutated: bool = res.get_verdict() == PermissionVerdict::Allow;
            let pending: Option<LlmPendingApproval> =
                if res.get_verdict() == PermissionVerdict::RequireApproval {
                    res.pending_approval_id().map(|aid: &str| {
                        let mut approval: LlmPendingApproval = LlmPendingApproval::new(
                            aid.to_string(),
                            res.get_rel_path().clone(),
                            format!(
                                "File edit to `{}` requires permission approval.",
                                res.get_rel_path()
                            ),
                        );
                        approval.set_tool_call_id(call.get_call_id().clone());
                        approval.set_tool_name(call.get_name().clone());
                        approval
                    })
                } else {
                    None
                };
            let verdict: &str = match res.get_verdict() {
                PermissionVerdict::Allow => JVAL_ALLOW,
                PermissionVerdict::RequireApproval => JVAL_REQUIRE_APPROVAL,
                PermissionVerdict::Deny => JVAL_DENY,
            };
            let diff: &FileDiffPayload = res.get_diff();
            let diff_obj: Value = json_obj(vec![
                (JKEY_REL_PATH, jstr(diff.get_rel_path())),
                (JKEY_ADDED_LINES, Value::from(diff.get_added_lines())),
                (JKEY_REMOVED_LINES, Value::from(diff.get_removed_lines())),
            ]);
            let payload: Value = json_obj(vec![
                (JKEY_OK, Value::Bool(mutated)),
                (JKEY_VERDICT, jstr(verdict)),
                (JKEY_REL_PATH, jstr(res.get_rel_path())),
                (JKEY_REPLACEMENTS, Value::from(applied_replacements)),
                (JKEY_BYTES_WRITTEN, Value::from(res.get_bytes_written())),
                (JKEY_DIFF, diff_obj),
            ]);
            let serialized: String =
                to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
            (serialized, mutated, pending)
        }
        AgentRpcResponse::Error { code, message } => (
            format_tool_error_with_hint(TOOL_EDIT_FILE, &code, &message, HINT_RUNTIME_RPC_ERROR),
            false,
            None,
        ),
        other => (
            to_string(&other).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
            false,
            None,
        ),
    }
}

/// Returns `true` when a serialized tool result JSON payload represents a failure or error outcome.
///
/// # Arguments
///
/// - `&str` - Serialized tool result JSON string.
///
/// # Returns
///
/// - `bool` - `true` if the tool invocation failed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn is_tool_result_error(tool_json: &str) -> bool {
    let Ok(val) = from_str::<Value>(tool_json) else {
        return false;
    };
    let Some(obj) = val.as_object() else {
        return false;
    };
    if obj.get(JKEY_OK).and_then(|v: &Value| v.as_bool()) == Some(false) {
        return true;
    }
    if matches!(
        obj.get(JKEY_VERDICT).and_then(|v: &Value| v.as_str()),
        Some(JVAL_ERROR) | Some(JVAL_DENY)
    ) {
        return true;
    }
    if let Some(exit_code) = obj.get(JKEY_EXIT_CODE).and_then(|v: &Value| v.as_i64())
        && exit_code != 0
    {
        return true;
    }
    obj.contains_key(RPC_ERR_KEY_VARIANT)
}

/// Merges a doom-loop corrective hint into a serialized JSON tool output string.
///
/// # Arguments
///
/// - `&str` - Serialized tool result JSON string.
/// - `&str` - Corrective strategy hint generated by [`ToolCallLoopGuard`].
///
/// # Returns
///
/// - `String` - Updated JSON payload carrying `loop_guard_hint` (and `hint` when absent).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn inject_loop_guard_hint(tool_json: &str, hint: &str) -> String {
    if let Ok(Value::Object(mut map)) = from_str::<Value>(tool_json) {
        let _: Option<Value> = map.insert(JKEY_LOOP_GUARD_HINT.to_string(), jstr(hint));
        if !map.contains_key(JKEY_HINT) {
            let _: Option<Value> = map.insert(JKEY_HINT.to_string(), jstr(hint));
        }
        return to_string(&Value::Object(map)).unwrap_or_else(|_| tool_json.to_string());
    }
    format!("{tool_json}\n[loop_guard_hint]: {hint}")
}

/// Parses and validates a `render_euv_ui` tool call JSON payload into a live [`DynamicUiBlock`] and compact JSON receipt.
///
/// # Arguments
///
/// - `&Value` - Repaired JSON arguments object supplied to `render_euv_ui`.
///
/// # Returns
///
/// - `Result<(DynamicUiBlock, String), String>` - Validated [`DynamicUiBlock`] and compact receipt JSON, or a validation diagnostic.
pub(crate) fn execute_render_euv_ui_tool(args: &Value) -> Result<(DynamicUiBlock, String), String> {
    let Some(openui_src) = args
        .get(JKEY_OPENUI)
        .or_else(|| args.get(JKEY_OPENUI_LANG))
        .and_then(Value::as_str)
        .filter(|src: &&str| !src.trim().is_empty())
    else {
        return Err(ERR_INVALID_DYNAMIC_UI_PAYLOAD.to_string());
    };
    let block: DynamicUiBlock = OpenUiLangParser::compile_to_block(openui_src, false)?;
    let kind: &str = block.component_kind();
    let receipt: Value = json_obj(vec![
        (JKEY_OK, Value::Bool(true)),
        (JKEY_MOUNTED, Value::Bool(true)),
        (JKEY_COMPONENT, jstr(kind)),
    ]);
    let serialized: String = to_string(&receipt).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
    Ok((block, serialized))
}

/// Registers a mounted [`DynamicUiBlock::LiveEuvApp`] in the runtime engine so agents can query its state and run handlers.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&DynamicUiBlock` - Mounted dynamic UI block.
fn register_dynamic_ui_block_in_engine(engine: &AgentRuntimeEngine, block: &DynamicUiBlock) {
    if let DynamicUiBlock::LiveEuvApp {
        app_id,
        title,
        initial_state,
        handlers,
        ..
    } = block
    {
        engine.register_dynamic_app(app_id, title, initial_state, handlers);
    }
}

/// Executes the `get_dynamic_ui_state` tool returning live state, scroll metrics, and last event for one or all dynamic apps.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&Value` - Parsed JSON tool arguments.
///
/// # Returns
///
/// - `String` - Serialized JSON response.
#[must_use]
pub(crate) fn execute_get_dynamic_ui_state_tool(
    engine: &AgentRuntimeEngine,
    args: &Value,
) -> String {
    let app_id: Option<&str> = args
        .get(JKEY_APP_ID)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty());
    let payload: Value = if let Some(id) = app_id {
        if let Some(snap) = engine.get_dynamic_app_snapshot(id) {
            json_obj(vec![
                (JKEY_OK, Value::Bool(true)),
                ("app", serde_json::to_value(&snap).unwrap_or(Value::Null)),
            ])
        } else {
            let available: Vec<Value> = engine
                .list_dynamic_apps()
                .into_iter()
                .map(|a: DynamicAppRuntimeSnapshot| Value::String(a.get_app_id().clone()))
                .collect();
            json_obj(vec![
                (JKEY_OK, Value::Bool(false)),
                (JKEY_ERROR, jstr("dynamic app not found")),
                (JKEY_APP_ID, jstr(id)),
                ("available_app_ids", Value::Array(available)),
            ])
        }
    } else {
        let apps: Vec<DynamicAppRuntimeSnapshot> = engine.list_dynamic_apps();
        let count: usize = apps.len();
        json_obj(vec![
            (JKEY_OK, Value::Bool(true)),
            (JKEY_RESULT_COUNT, Value::Number(count.into())),
            ("apps", serde_json::to_value(&apps).unwrap_or(Value::Null)),
        ])
    };
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Executes the `get_dynamic_ui_events` tool querying captured dynamic UI interaction and emitted runtime events.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&Value` - Parsed JSON tool arguments.
///
/// # Returns
///
/// - `String` - Serialized JSON response.
#[must_use]
pub(crate) fn execute_get_dynamic_ui_events_tool(
    engine: &AgentRuntimeEngine,
    args: &Value,
) -> String {
    let app_id: Option<&str> = args.get(JKEY_APP_ID).and_then(Value::as_str);
    let event_type: Option<&str> = args.get(JKEY_EVENT_TYPE).and_then(Value::as_str);
    let limit: usize = args
        .get(JKEY_LIMIT)
        .and_then(Value::as_u64)
        .map(|n: u64| n as usize)
        .unwrap_or(20);
    let events: Vec<DynamicUiEventRecord> =
        engine.query_dynamic_ui_events(app_id, event_type, limit);
    let count: usize = events.len();
    let payload: Value = json_obj(vec![
        (JKEY_OK, Value::Bool(true)),
        (JKEY_RESULT_COUNT, Value::Number(count.into())),
        (
            "events",
            serde_json::to_value(&events).unwrap_or(Value::Null),
        ),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Executes the `run_dynamic_logic` tool running sandboxed [`DynamicLogicOp`] pipelines and/or named handlers.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&Value` - Parsed JSON tool arguments.
///
/// # Returns
///
/// - `String` - Serialized JSON execution report.
#[must_use]
pub(crate) fn execute_run_dynamic_logic_tool(engine: &AgentRuntimeEngine, args: &Value) -> String {
    let app_id: Option<&str> = args.get(JKEY_APP_ID).and_then(Value::as_str);
    let handler_id: Option<&str> = args
        .get(JKEY_HANDLER_ID)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty());
    let ops: Vec<DynamicLogicOp> = match args.get(JKEY_OPS) {
        Some(raw) if !raw.is_null() => match serde_json::from_value(raw.clone()) {
            Ok(parsed) => parsed,
            Err(err) => {
                return format_tool_error_with_hint(
                    TOOL_RUN_DYNAMIC_LOGIC,
                    RPC_ERR_BAD_REQUEST,
                    &format!("invalid ops payload: {err}"),
                    HINT_RUN_DYNAMIC_LOGIC,
                );
            }
        },
        _ => Vec::new(),
    };
    if handler_id.is_none() && ops.is_empty() {
        return format_tool_error_with_hint(
            TOOL_RUN_DYNAMIC_LOGIC,
            RPC_ERR_BAD_REQUEST,
            "either `ops` or `handler_id` must be provided",
            HINT_RUN_DYNAMIC_LOGIC,
        );
    }
    let extra_state: Option<BTreeMap<String, Value>> = args
        .get(JKEY_STATE)
        .and_then(Value::as_object)
        .map(|obj: &Map<String, Value>| {
            obj.iter()
                .map(|(k, v): (&String, &Value)| (k.clone(), v.clone()))
                .collect()
        });
    let locals: BTreeMap<String, Value> = args
        .get(JKEY_LOCALS)
        .and_then(Value::as_object)
        .map(|obj: &Map<String, Value>| {
            obj.iter()
                .map(|(k, v): (&String, &Value)| (k.clone(), v.clone()))
                .collect()
        })
        .unwrap_or_default();
    let persist: bool = args
        .get(JKEY_PERSIST)
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let report: DynamicLogicExecutionReport = engine.run_dynamic_app_logic(
        app_id,
        handler_id,
        &ops,
        extra_state.as_ref(),
        &locals,
        persist,
    );
    let ok: bool = report.try_get_error().is_none();
    let payload: Value = json_obj(vec![
        (JKEY_OK, Value::Bool(ok)),
        (
            "report",
            serde_json::to_value(&report).unwrap_or(Value::Null),
        ),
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
pub(crate) fn execute_agent_tool_call(
    engine: &AgentRuntimeEngine,
    call: &LlmToolCall,
) -> (String, bool, Option<LlmPendingApproval>) {
    let (args, _normalized_json): (Value, String) =
        repair_tool_call_arguments(call.get_name(), call.get_arguments_json());
    let origin: String = engine.device_info().get_device_id().clone();
    if call.get_name().as_str() == TOOL_EDIT_FILE {
        return execute_edit_file_tool(engine, &args, &origin, call);
    }
    if call.get_name().as_str() == TOOL_RENDER_EUV_UI {
        let out_json: String = match execute_render_euv_ui_tool(&args) {
            Ok((block, receipt)) => {
                register_dynamic_ui_block_in_engine(engine, &block);
                receipt
            }
            Err(err_msg) => format_tool_error_with_hint(
                TOOL_RENDER_EUV_UI,
                RPC_ERR_BAD_REQUEST,
                &err_msg,
                HINT_RENDER_EUV_UI,
            ),
        };
        return (out_json, false, None);
    }
    if call.get_name().as_str() == TOOL_GET_DYNAMIC_UI_STATE {
        return (
            execute_get_dynamic_ui_state_tool(engine, &args),
            false,
            None,
        );
    }
    if call.get_name().as_str() == TOOL_GET_DYNAMIC_UI_EVENTS {
        return (
            execute_get_dynamic_ui_events_tool(engine, &args),
            false,
            None,
        );
    }
    if call.get_name().as_str() == TOOL_RUN_DYNAMIC_LOGIC {
        return (execute_run_dynamic_logic_tool(engine, &args), false, None);
    }
    if is_vision_tool_name(call.get_name()) {
        let outcome: VisionToolExecutionOutcome =
            engine.execute_vision_tool(call.get_name(), &args);
        return (outcome.get_json_output().clone(), false, None);
    }
    if is_a2a_tool_name(call.get_name()) {
        let registry: A2aPeerRegistry = a2a_registry_for_engine(engine);
        return (
            execute_a2a_tool_call(&registry, call.get_name(), &args),
            false,
            None,
        );
    }
    if is_omni_tool_name(call.get_name()) {
        let mem_store: OmniMemoryStore = omni_memory_store_for_engine(engine);
        if let Some((out, mutated, maybe_approval)) =
            try_execute_omni_tool(engine, &mem_store, call.get_name(), &args)
        {
            return (out, mutated, maybe_approval);
        }
    }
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
            let start_line_opt: Option<usize> = args
                .get(JKEY_START_LINE)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize);
            let end_line_opt: Option<usize> = args
                .get(JKEY_END_LINE)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize);
            if start_line_opt.is_some() || end_line_opt.is_some() {
                let ranged_resp: AgentRpcResponse =
                    engine.dispatch_rpc(AgentRpcRequest::ReadFile {
                        path,
                        max_bytes: MAX_EDIT_FILE_BYTES,
                    });
                return (
                    format_ranged_read_file_response(ranged_resp, start_line_opt, end_line_opt),
                    false,
                    None,
                );
            }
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
            let rel_path: Option<String> = args
                .get(JKEY_PATH)
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty())
                .map(str::to_string);
            let glob: Option<String> = args
                .get(JKEY_GLOB)
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty())
                .map(str::to_string);
            let case_sensitive: bool = args
                .get(JKEY_CASE_SENSITIVE)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            let files_only: bool = args
                .get(JKEY_FILES_ONLY)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            let context_lines: usize = args
                .get(JKEY_CONTEXT_LINES)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(0);
            let max_hits: usize = args
                .get(JKEY_MAX_RESULTS)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(WORKSPACE_MAX_SEARCH_HITS_DEFAULT);
            let opts: WorkspaceSearchOptions = WorkspaceSearchOptions {
                query,
                rel_path,
                glob,
                case_sensitive,
                files_only,
                context_lines,
                max_hits,
            };
            let ws_root: String = engine.device_info().get_workspace_root().clone();
            match search_workspace_text_scoped(Path::new(&ws_root), &opts) {
                Ok(outcome) => {
                    let match_vals: Vec<Value> = outcome
                        .get_matches()
                        .iter()
                        .cloned()
                        .map(Value::String)
                        .collect();
                    let mut fields: Vec<(&str, Value)> = vec![
                        (JKEY_MATCHES, Value::Array(match_vals)),
                        (JKEY_TOTAL_MATCHES, Value::from(outcome.get_total_matches())),
                        (JKEY_FILES_SCANNED, Value::from(outcome.get_files_scanned())),
                        (JKEY_TRUNCATED, Value::Bool(outcome.get_truncated())),
                        (JKEY_TIMED_OUT, Value::Bool(outcome.get_timed_out())),
                        (
                            JKEY_SCOPE_PATH,
                            Value::String(outcome.get_scope_path().clone()),
                        ),
                    ];
                    if let Some(warning) = outcome.try_get_scope_warning() {
                        fields.push((JKEY_SCOPE_WARNING, Value::String(warning.to_string())));
                    }
                    let payload: Value = json_obj(fields);
                    return (
                        to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    );
                }
                Err(err) => {
                    return (
                        format_tool_error_with_hint(
                            TOOL_SEARCH_FILES,
                            RPC_ERR_BAD_REQUEST,
                            &err,
                            HINT_SEARCH_SCOPE,
                        ),
                        false,
                        None,
                    );
                }
            }
        }
        TOOL_RUN_COMMAND => {
            let command: String = args
                .get(JKEY_COMMAND)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let cwd: Option<String> = args
                .get(JKEY_CWD)
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty())
                .map(str::to_string);
            engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
                command,
                cwd,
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
            let out_json: String = match engine.read_single_skill_for_tool(&skill_id) {
                Ok(payload) => {
                    if let Some(home) = engine.user_home() {
                        let usage_path: PathBuf =
                            home.join(AGENT_CONFIG_DIR_NAME).join(SKILL_USAGE_FILE_NAME);
                        let _: Result<SkillUsageStore, String> =
                            record_skill_usage_at(&usage_path, &skill_id, current_llm_epoch_secs());
                    }
                    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
                }
                Err((code, message)) => format_tool_error_with_hint(
                    TOOL_LOAD_SKILL,
                    &code,
                    &message,
                    HINT_SKILL_UNAVAILABLE_PENDING_COMPACT,
                ),
            };
            return (out_json, false, None);
        }
        other => {
            return (
                format_tool_error_with_hint(
                    other,
                    RPC_ERR_BAD_REQUEST,
                    &format!("unknown tool `{other}`"),
                    HINT_UNKNOWN_TOOL,
                ),
                false,
                None,
            );
        }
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
        AgentRpcResponse::Error { code, message } => {
            format_tool_error_with_hint(call.get_name(), code, message, HINT_RUNTIME_RPC_ERROR)
        }
        _ => to_string(&resp).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
    };
    (serialized, mutated, pending_approval)
}

/// Formats a ranged `read_file` response slicing 1-based inclusive `[start_line..=end_line]` with `total_lines` and `remaining_lines` metadata.
///
/// # Arguments
///
/// - `AgentRpcResponse` - Underlying `ReadFile` RPC response.
/// - `Option<usize>` - Optional 1-based inclusive starting line number.
/// - `Option<usize>` - Optional 1-based inclusive ending line number.
///
/// # Returns
///
/// - `String` - Compact JSON payload containing the requested line slice and metadata, or a structured tool error.
#[must_use]
fn format_ranged_read_file_response(
    resp: AgentRpcResponse,
    start_line_opt: Option<usize>,
    end_line_opt: Option<usize>,
) -> String {
    let preview: FilePreviewPayload = match resp {
        AgentRpcResponse::FilePreview(item) => item,
        AgentRpcResponse::Error { code, message } => {
            return format_tool_error_with_hint(
                TOOL_READ_FILE,
                &code,
                &message,
                HINT_RUNTIME_RPC_ERROR,
            );
        }
        other => return to_string(&other).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
    };
    let raw_content: &str = preview.get_content().as_str();
    if raw_content.starts_with(BINARY_PREVIEW_PREFIX) {
        let payload: Value = json_obj(vec![
            (JKEY_REL_PATH, jstr(preview.get_rel_path())),
            (JKEY_LANGUAGE, jstr(preview.get_language())),
            (JKEY_CONTENT, jstr(raw_content)),
            (JKEY_BYTE_LEN, Value::from(preview.get_size_bytes())),
            (JKEY_TRUNCATED, Value::Bool(preview.get_truncated())),
            (JKEY_TOTAL_LINES, Value::from(preview.get_line_count())),
            (JKEY_REMAINING_LINES, Value::from(0usize)),
        ]);
        return to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
    }
    let all_lines: Vec<&str> = raw_content.lines().collect();
    let total_lines: usize = all_lines.len();
    let start_1: usize = start_line_opt.unwrap_or(1).max(1);
    let end_1_raw: usize = end_line_opt.unwrap_or(total_lines);
    let (sliced_text, actual_end_1, remaining_lines): (String, usize, usize) =
        if total_lines == 0 || start_1 > total_lines {
            (String::new(), 0, 0)
        } else {
            let end_1: usize = end_1_raw.clamp(start_1, total_lines);
            let start_idx: usize = start_1.saturating_sub(1);
            let slice_str: String = all_lines[start_idx..end_1].join("\n");
            let rem: usize = total_lines.saturating_sub(end_1);
            (slice_str, end_1, rem)
        };
    let payload: Value = json_obj(vec![
        (JKEY_REL_PATH, jstr(preview.get_rel_path())),
        (JKEY_LANGUAGE, jstr(preview.get_language())),
        (JKEY_START_LINE, Value::from(start_1)),
        (JKEY_END_LINE, Value::from(actual_end_1)),
        (JKEY_TOTAL_LINES, Value::from(total_lines)),
        (JKEY_REMAINING_LINES, Value::from(remaining_lines)),
        (JKEY_BYTE_LEN, Value::from(preview.get_size_bytes())),
        (
            JKEY_TRUNCATED,
            Value::Bool(preview.get_truncated() || remaining_lines > 0),
        ),
        (JKEY_CONTENT, jstr(&sliced_text)),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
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
pub(crate) fn build_llm_http_client(timeout_secs: u64) -> HttpClient {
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

/// Builds the ordered HTTP request headers (optional `Content-Type`, wire-protocol authentication, and custom profile headers) shared across native and WebAssembly LLM transports.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile defining wire protocol and custom headers.
/// - `&str` - Resolved runtime API key secret (empty skips authentication headers).
/// - `bool` - Whether to include `Content-Type: application/json`.
///
/// # Returns
///
/// - `Vec<(String, String)>` - Ordered `(header_name, header_value)` pairs ready for native HTTP or browser `fetch()`.
#[must_use]
pub(crate) fn build_provider_request_headers(
    profile: &ModelProviderProfile,
    resolved_key: &str,
    include_json_content_type: bool,
) -> Vec<(String, String)> {
    let mut headers: Vec<(String, String)> = Vec::new();
    if include_json_content_type {
        headers.push((HEADER_CONTENT_TYPE.to_string(), MIME_JSON.to_string()));
    }
    match profile.get_wire_api() {
        ProviderWireApi::OpenAiChat | ProviderWireApi::OpenAiResponses => {
            if !resolved_key.is_empty() {
                headers.push((
                    HEADER_AUTHORIZATION.to_string(),
                    format!("{AUTH_BEARER_PREFIX}{resolved_key}"),
                ));
            }
        }
        ProviderWireApi::AnthropicMessages => {
            if !resolved_key.is_empty() {
                headers.push((HEADER_ANTHROPIC_KEY.to_string(), resolved_key.to_string()));
            }
            headers.push((
                HEADER_ANTHROPIC_VERSION.to_string(),
                ANTHROPIC_API_VERSION.to_string(),
            ));
        }
        ProviderWireApi::GeminiGenerateContent => {
            if !resolved_key.is_empty() {
                headers.push((HEADER_GEMINI_KEY.to_string(), resolved_key.to_string()));
            }
        }
    }
    for (hk, hv) in profile.get_custom_headers().iter() {
        let trimmed_key: &str = hk.trim();
        if trimmed_key.is_empty() {
            continue;
        }
        let trimmed_val: String = hv.trim().to_string();
        if let Some(existing) = headers
            .iter_mut()
            .find(|(k, _): &&mut (String, String)| k.eq_ignore_ascii_case(trimmed_key))
        {
            existing.0 = trimmed_key.to_string();
            existing.1 = trimmed_val;
        } else {
            headers.push((trimmed_key.to_string(), trimmed_val));
        }
    }
    headers
}

/// Validates `profile` and builds the provider-specific `/models` discovery endpoint URL shared across native and WebAssembly transports.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile.
///
/// # Returns
///
/// - `Result<String, String>` - Normalized `/models` endpoint URL or validation error.
pub(crate) fn build_provider_models_url(profile: &ModelProviderProfile) -> Result<String, String> {
    profile.validate()?;
    let base: String = profile.normalized_base_url();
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
    Ok(url)
}

/// Parses a provider `/models` JSON response body (OpenAI `data[].id` or Gemini/generic `models[].name|id`) into a sorted, deduplicated model ID list.
///
/// # Arguments
///
/// - `&str` - Request URL included in JSON decode diagnostics.
/// - `&str` - Raw UTF-8 JSON response body text.
///
/// # Returns
///
/// - `Result<Vec<String>, String>` - Sorted, deduplicated model identifiers or parse error.
pub(crate) fn parse_provider_models_response(
    url: &str,
    body_text: &str,
) -> Result<Vec<String>, String> {
    let parsed: Value = from_str::<Value>(body_text)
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

/// Formats a browser `fetch()` failure into an actionable diagnostic message, attaching CORS guidance when browser cross-origin restrictions or network errors occur.
///
/// # Arguments
///
/// - `&str` - Target endpoint URL requested by the browser.
/// - `&str` - Raw error string returned by the browser `fetch()` promise or HTTP layer.
///
/// # Returns
///
/// - `String` - Human-readable diagnostic message with CORS mitigation guidance when applicable.
#[must_use]
pub(crate) fn format_web_fetch_error(url: &str, raw_err: &str) -> String {
    let clean_err: &str = raw_err.trim();
    let lower: String = clean_err.to_ascii_lowercase();
    let is_cors_or_net: bool = WEB_CORS_ERROR_MARKERS
        .iter()
        .any(|marker: &&str| lower.contains(marker));
    if is_cors_or_net {
        format!("Web fetch to `{url}` failed ({clean_err}). {WEB_CORS_HINT_SUFFIX}")
    } else if clean_err.is_empty() {
        format!("Web fetch to `{url}` failed. {WEB_CORS_HINT_SUFFIX}")
    } else {
        clean_err.to_string()
    }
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
    for (hk, hv) in build_provider_request_headers(profile, resolved_key, include_json_content_type)
    {
        let _: &mut RequestBuilder = req.header(hk, hv);
    }
}

/// Fetches an HTTP(S) resource for dynamic `LiveEuvApp` `HttpFetch` logic handlers with a 10-second timeout and 256 KiB response body cap.
///
/// # Arguments
///
/// - `&str` - Target `http://` or `https://` URL.
///
/// # Returns
///
/// - `Result<String, String>` - Bounded UTF-8 response body text on HTTP 2xx, or diagnostic error string.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn fetch_dynamic_ui_http_get(url: &str) -> Result<String, String> {
    let trimmed: &str = url.trim();
    if !(trimmed.starts_with(HTTP_SCHEME_PREFIX) || trimmed.starts_with(HTTPS_SCHEME_PREFIX)) {
        return Err(ERR_DYNAMIC_UI_URL_SCHEME.to_string());
    }
    let client: HttpClient = build_llm_http_client(DYNAMIC_UI_HTTP_TIMEOUT_SECS);
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let resp: HttpResponse =
        send_http_with_retry(&policy, &cancel, trimmed, || client.get(trimmed).send())?;
    let body_text: String = resp.text();
    if body_text.len() <= DYNAMIC_UI_HTTP_MAX_BYTES {
        return Ok(body_text);
    }
    let mut end_idx: usize = DYNAMIC_UI_HTTP_MAX_BYTES;
    while end_idx > 0 && !body_text.is_char_boundary(end_idx) {
        end_idx -= 1;
    }
    Ok(body_text[..end_idx].to_string())
}

/// WebAssembly stub returning an unsupported error for native dynamic UI HTTP fetches.
///
/// # Arguments
///
/// - `&str` - Target HTTP(S) URL (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<String, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn fetch_dynamic_ui_http_get(_url: &str) -> Result<String, String> {
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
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
pub(crate) fn fetch_provider_models(profile: &ModelProviderProfile) -> Result<Vec<String>, String> {
    let url: String = build_provider_models_url(profile)?;
    let key: String = resolve_profile_api_key(profile);
    let client: HttpClient = build_llm_http_client(LLM_PROBE_TIMEOUT_SECS);
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
        let mut req: RequestBuilder = client.get(&url);
        apply_request_headers(&mut req, profile, &key, false);
        req.send()
    })?;
    let body_text: String = resp.text();
    parse_provider_models_response(&url, &body_text)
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
pub(crate) fn fetch_provider_models(
    _profile: &ModelProviderProfile,
) -> Result<Vec<String>, String> {
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// Extracts an upstream HTTP status code from a formatted `Upstream HTTP <code> ...` error message.
///
/// # Arguments
///
/// - `&str` - Diagnostic error string returned by `send_http_with_retry` or provider helpers.
///
/// # Returns
///
/// - `Option<u16>` - Parsed HTTP status code (`100..=599`) when present.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn extract_http_status_from_error(err_msg: &str) -> Option<u16> {
    let idx: usize = err_msg.find(LLM_ERR_UPSTREAM_HTTP_PREFIX)?;
    let rest: &str = &err_msg[(idx + LLM_ERR_UPSTREAM_HTTP_PREFIX.len())..];
    let digits: &str = rest.split_whitespace().next()?;
    let code: u16 = digits.parse::<u16>().ok()?;
    if (100..=599).contains(&code) {
        Some(code)
    } else {
        None
    }
}

/// Executes a minimal `POST /messages` connectivity probe for Anthropic-compatible gateways that reject or omit `GET /models`.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target Anthropic-compatible provider profile.
///
/// # Returns
///
/// - `Result<u16, (u16, String)>` - Upstream HTTP status code on success, or `(parsed_http_status, diagnostic)` on failure.
#[cfg(not(target_arch = "wasm32"))]
fn probe_anthropic_messages_endpoint(profile: &ModelProviderProfile) -> Result<u16, (u16, String)> {
    let base: String = profile.normalized_base_url();
    let url: String = if base.ends_with(ANTHROPIC_V1_SUFFIX) {
        format!("{base}{LLM_ANTHROPIC_MESSAGES_PATH}")
    } else {
        format!("{base}{LLM_ANTHROPIC_V1_MESSAGES_PATH}")
    };
    let body_val: Value = json_obj(vec![
        (JKEY_MODEL, jstr(profile.get_model_id())),
        (JKEY_MAX_TOKENS, Value::from(1u32)),
        (
            JKEY_MESSAGES,
            Value::Array(vec![json_obj(vec![
                (JKEY_ROLE, jstr(JVAL_USER)),
                (JKEY_CONTENT, jstr(LLM_ANTHROPIC_PROBE_PING)),
            ])]),
        ),
    ]);
    let body_bytes: Vec<u8> = to_vec(&body_val)
        .map_err(|err: Error| (0u16, format!("serialize probe body failed: {err}")))?;
    let key: String = resolve_profile_api_key(profile);
    let client: HttpClient = build_llm_http_client(LLM_PROBE_TIMEOUT_SECS);
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &url, || {
        let mut req: RequestBuilder = client.post(&url);
        apply_request_headers(&mut req, profile, &key, true);
        let _: &mut RequestBuilder = req.body(body_bytes.clone());
        req.send()
    })
    .map_err(|err: String| {
        let status: u16 = extract_http_status_from_error(&err).unwrap_or(0);
        (status, err)
    })?;
    let status_u16: u16 = u16::try_from(resp.get_status_code()).unwrap_or(200);
    Ok(status_u16)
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
pub(crate) fn test_provider_connection(
    profile: &ModelProviderProfile,
) -> ModelConnectionTestResult {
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
            let status_code: u16 = extract_http_status_from_error(&err_msg).unwrap_or(0);
            if profile.get_wire_api() == ProviderWireApi::AnthropicMessages
                && LLM_ANTHROPIC_PROBE_FALLBACK_STATUSES.contains(&status_code)
            {
                match probe_anthropic_messages_endpoint(profile) {
                    Ok(probe_status) => {
                        let latency_ms: u64 = started.elapsed().as_millis() as u64;
                        return ModelConnectionTestResult::new(
                            true,
                            probe_status,
                            latency_ms,
                            1,
                            format!(
                                "Connected to {} via /messages probe ({latency_ms}ms · model `{}`)",
                                profile.get_name(),
                                profile.get_model_id()
                            ),
                        );
                    }
                    Err((probe_status, probe_err)) => {
                        let latency_ms: u64 = started.elapsed().as_millis() as u64;
                        return ModelConnectionTestResult::new(
                            false,
                            probe_status,
                            latency_ms,
                            0,
                            probe_err,
                        );
                    }
                }
            }
            let latency_ms: u64 = started.elapsed().as_millis() as u64;
            ModelConnectionTestResult::new(false, status_code, latency_ms, 0, err_msg)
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
pub(crate) fn test_provider_connection(
    _profile: &ModelProviderProfile,
) -> ModelConnectionTestResult {
    ModelConnectionTestResult::new(false, 0, 0, 0, ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// Returns `true` when a provider finish or stop reason indicates output stopped because of token limits.
///
/// # Arguments
///
/// - `&str` - Raw finish or stop reason token from OpenAI, Anthropic, or Gemini.
///
/// # Returns
///
/// - `bool` - `true` when output was truncated by `max_tokens` / `length` / `MAX_TOKENS`.
#[must_use]
pub(crate) fn is_truncation_finish_reason(reason: &str) -> bool {
    let trimmed: &str = reason.trim();
    trimmed.eq_ignore_ascii_case(FINISH_REASON_LENGTH)
        || trimmed.eq_ignore_ascii_case(FINISH_REASON_MAX_TOKENS)
        || trimmed.eq_ignore_ascii_case(FINISH_REASON_MAX_OUTPUT_TOKENS)
        || trimmed.eq_ignore_ascii_case(FINISH_REASON_GEMINI_MAX_TOKENS)
}

/// Extracts tool-call JSON arguments text from either a JSON string or an inline JSON object value.
///
/// # Arguments
///
/// - `&Value` - Raw `arguments` field value emitted by an upstream provider or proxy.
///
/// # Returns
///
/// - `Option<String>` - Serialized arguments string when non-empty.
#[must_use]
pub(crate) fn extract_json_arguments_text(val: &Value) -> Option<String> {
    match val {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Object(_) => to_string(val).ok(),
        _ => None,
    }
}

/// Extracts server-authoritative `(prompt_tokens, cache_read_tokens, cache_creation_tokens)` from OpenAI Chat, OpenAI Responses, DeepSeek, or Anthropic-via-OpenAI proxy JSON usage payloads.
///
/// # Arguments
///
/// - `&Value` - Decoded JSON response or SSE chunk containing an optional `usage` object.
///
/// # Returns
///
/// - `(u32, u64, u64)` - Server-reported `(prompt_tokens, cache_read_tokens, cache_creation_tokens)`.
pub(crate) fn extract_openai_server_cache_usage(parsed: &Value) -> (u32, u64, u64) {
    let raw_prompt: u64 = parsed
        .pointer(JPTR_USAGE_PROMPT_TOKENS)
        .or_else(|| parsed.pointer(JPTR_USAGE_INPUT_TOKENS))
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let cache_read: u64 = parsed
        .pointer(JPTR_OPENAI_CHAT_CACHED_TOKENS)
        .or_else(|| parsed.pointer(JPTR_OPENAI_CHAT_CACHE_READ_TOKENS))
        .or_else(|| parsed.pointer(JPTR_OPENAI_RESPONSES_CACHED_TOKENS))
        .or_else(|| parsed.pointer(JPTR_OPENAI_RESPONSES_CACHE_READ_TOKENS))
        .or_else(|| parsed.pointer(JPTR_DEEPSEEK_CACHE_HIT_TOKENS))
        .or_else(|| parsed.pointer(JPTR_USAGE_CACHE_READ_INPUT_TOKENS))
        .or_else(|| parsed.pointer(JPTR_USAGE_CACHED_TOKENS))
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let cache_create: u64 = parsed
        .pointer(JPTR_USAGE_CACHE_CREATION_INPUT_TOKENS)
        .or_else(|| parsed.pointer(JPTR_OPENAI_CHAT_CACHE_CREATE_TOKENS))
        .or_else(|| parsed.pointer(JPTR_OPENAI_CHAT_CACHE_WRITE_TOKENS))
        .or_else(|| parsed.pointer(JPTR_OPENAI_RESPONSES_CACHE_CREATE_TOKENS))
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let cache_miss: u64 = parsed
        .pointer(JPTR_DEEPSEEK_CACHE_MISS_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let any_cache_reported: bool = cache_read.max(cache_create).max(cache_miss) > 0;
    let server_prompt: u64 = if raw_prompt == 0 && any_cache_reported {
        cache_read
            .saturating_add(cache_create)
            .saturating_add(cache_miss)
    } else if cache_miss > 0 {
        raw_prompt.max(cache_read.saturating_add(cache_miss))
    } else {
        raw_prompt.max(cache_read.saturating_add(cache_create))
    };
    (server_prompt as u32, cache_read, cache_create)
}

/// Parses one OpenAI Chat Completions JSON response into a [`ProviderStepResponse`] including truncation metadata.
///
/// # Arguments
///
/// - `&Value` - Decoded OpenAI Chat Completions JSON response.
///
/// # Returns
///
/// - `ProviderStepResponse` - Assistant text, tool calls, token counts, and truncation flags.
pub(crate) fn parse_openai_chat_response_detailed(parsed: &Value) -> ProviderStepResponse {
    let (prompt_tok, cache_read_tok, cache_create_tok): (u32, u64, u64) =
        extract_openai_server_cache_usage(parsed);
    let comp_tok: u32 = parsed
        .pointer(JPTR_USAGE_COMPLETION_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let finish_reason: String = parsed
        .pointer(JPTR_CHOICES_0_FINISH_REASON)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let was_truncated: bool = is_truncation_finish_reason(&finish_reason);
    let mut resp: ProviderStepResponse = ProviderStepResponse::default();
    let _: &mut ProviderStepResponse = resp
        .set_prompt_tokens(prompt_tok)
        .set_completion_tokens(comp_tok)
        .set_cache_read_tokens(cache_read_tok)
        .set_cache_creation_tokens(cache_create_tok)
        .set_was_truncated(was_truncated)
        .set_finish_reason(finish_reason);
    let Some(msg) = parsed.pointer(JPTR_CHOICES_0_MESSAGE) else {
        return resp;
    };
    let mut reasoning_text: String = msg
        .get(JKEY_REASONING_CONTENT)
        .or_else(|| msg.get(JKEY_REASONING))
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let raw_content: &str = msg
        .get(JKEY_CONTENT)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    let mut text: String = String::new();
    let mut splitter: ThinkTagStreamSplitter = ThinkTagStreamSplitter::default();
    splitter.push(
        raw_content,
        &mut |chunk: &str| text.push_str(chunk),
        &mut |r_chunk: &str| reasoning_text.push_str(r_chunk),
    );
    splitter.finish(
        &mut |chunk: &str| text.push_str(chunk),
        &mut |r_chunk: &str| reasoning_text.push_str(r_chunk),
    );
    let had_reasoning: bool = !reasoning_text.is_empty();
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
                .and_then(extract_json_arguments_text)
                .unwrap_or_else(|| EMPTY_JSON_OBJ.to_string());
            if !name.is_empty() {
                calls.push(LlmToolCall::new(call_id, name, args_json));
            }
        }
    }
    let _: &mut ProviderStepResponse = resp
        .set_text(text)
        .set_tool_calls(calls)
        .set_had_reasoning(had_reasoning)
        .set_reasoning_text(reasoning_text);
    resp
}

/// Parses one OpenAI `/responses` (Codex) JSON response into a [`ProviderStepResponse`] including incomplete/truncation telemetry.
///
/// # Arguments
///
/// - `&Value` - Decoded OpenAI Responses JSON payload.
///
/// # Returns
///
/// - `ProviderStepResponse` - Assistant text, tool calls, token counts, and truncation flags.
pub(crate) fn parse_openai_responses_payload_detailed(parsed: &Value) -> ProviderStepResponse {
    let (prompt_tok, cache_read_tok, cache_create_tok): (u32, u64, u64) =
        extract_openai_server_cache_usage(parsed);
    let comp_tok: u32 = parsed
        .pointer(JPTR_USAGE_OUTPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let status: &str = parsed
        .get(JKEY_STATUS)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    let incomplete_reason: &str = parsed
        .pointer(JPTR_RESPONSES_INCOMPLETE_REASON)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    let was_truncated: bool = is_truncation_finish_reason(incomplete_reason)
        || (status.eq_ignore_ascii_case(FINISH_STATUS_INCOMPLETE) && incomplete_reason.is_empty());
    let finish_reason: String = if !incomplete_reason.is_empty() {
        incomplete_reason.to_string()
    } else {
        status.to_string()
    };
    let mut text_parts: Vec<String> = Vec::new();
    let mut reasoning_parts: Vec<String> = Vec::new();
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
            } else if kind == JVAL_REASONING {
                if let Some(summary) = item.get(JKEY_SUMMARY).and_then(|v: &Value| v.as_array()) {
                    for part in summary.iter() {
                        if let Some(txt) = part.get(JKEY_TEXT).and_then(|v: &Value| v.as_str())
                            && !txt.is_empty()
                        {
                            reasoning_parts.push(txt.to_string());
                        }
                    }
                }
                if let Some(content) = item.get(JKEY_CONTENT).and_then(|v: &Value| v.as_array()) {
                    for part in content.iter() {
                        if let Some(txt) = part.get(JKEY_TEXT).and_then(|v: &Value| v.as_str())
                            && !txt.is_empty()
                        {
                            reasoning_parts.push(txt.to_string());
                        }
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
                    .and_then(extract_json_arguments_text)
                    .unwrap_or_else(|| EMPTY_JSON_OBJ.to_string());
                if !name.is_empty() {
                    calls.push(LlmToolCall::new(call_id, name, args));
                }
            }
        }
    }
    let reasoning_text: String = reasoning_parts.join("\n");
    let had_reasoning: bool = !reasoning_text.is_empty();
    let mut resp: ProviderStepResponse = ProviderStepResponse::default();
    let _: &mut ProviderStepResponse = resp
        .set_text(text_parts.join("\n"))
        .set_tool_calls(calls)
        .set_prompt_tokens(prompt_tok)
        .set_completion_tokens(comp_tok)
        .set_cache_read_tokens(cache_read_tok)
        .set_cache_creation_tokens(cache_create_tok)
        .set_was_truncated(was_truncated)
        .set_finish_reason(finish_reason)
        .set_had_reasoning(had_reasoning)
        .set_reasoning_text(reasoning_text);
    resp
}

/// Parses one Anthropic `/v1/messages` JSON response into a [`ProviderStepResponse`] including `stop_reason` truncation detection.
///
/// # Arguments
///
/// - `&Value` - Decoded Anthropic Messages JSON payload.
///
/// # Returns
///
/// - `ProviderStepResponse` - Assistant text, tool calls, token counts, and truncation flags.
pub(crate) fn parse_anthropic_response_detailed(parsed: &Value) -> ProviderStepResponse {
    let base_in: u64 = parsed
        .pointer(JPTR_USAGE_INPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let cache_create_in: u64 = parsed
        .pointer(JPTR_USAGE_CACHE_CREATION_INPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let cache_read_in: u64 = parsed
        .pointer(JPTR_USAGE_CACHE_READ_INPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let prompt_tok: u32 = base_in
        .saturating_add(cache_create_in)
        .saturating_add(cache_read_in) as u32;
    let comp_tok: u32 = parsed
        .pointer(JPTR_USAGE_OUTPUT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let finish_reason: String = parsed
        .get(JKEY_STOP_REASON)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let was_truncated: bool = is_truncation_finish_reason(&finish_reason);
    let mut text_parts: Vec<String> = Vec::new();
    let mut reasoning_parts: Vec<String> = Vec::new();
    let mut thinking_blocks: Vec<LlmThinkingBlock> = Vec::new();
    let mut had_reasoning: bool = false;
    let mut calls: Vec<LlmToolCall> = Vec::new();
    if let Some(blocks) = parsed.get(JKEY_CONTENT).and_then(|v: &Value| v.as_array()) {
        for (idx, block) in blocks.iter().enumerate() {
            let kind: &str = block
                .get(JKEY_TYPE)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            if kind == JVAL_THINKING {
                let thinking: String = block
                    .get(JKEY_THINKING)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let signature: String = block
                    .get(JKEY_SIGNATURE)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !thinking.is_empty() {
                    had_reasoning = true;
                    reasoning_parts.push(thinking.clone());
                }
                if !thinking.is_empty() || !signature.is_empty() {
                    thinking_blocks.push(LlmThinkingBlock::thinking(thinking, signature));
                }
            } else if kind == JVAL_REDACTED_THINKING {
                let data: String = block
                    .get(JKEY_DATA)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !data.is_empty() {
                    had_reasoning = true;
                    thinking_blocks.push(LlmThinkingBlock::redacted(data));
                }
            } else if kind == JVAL_TEXT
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
    let mut resp: ProviderStepResponse = ProviderStepResponse::default();
    let _: &mut ProviderStepResponse = resp
        .set_text(text_parts.join("\n"))
        .set_tool_calls(calls)
        .set_prompt_tokens(prompt_tok)
        .set_completion_tokens(comp_tok)
        .set_cache_read_tokens(cache_read_in)
        .set_cache_creation_tokens(cache_create_in)
        .set_was_truncated(was_truncated)
        .set_finish_reason(finish_reason)
        .set_had_reasoning(had_reasoning)
        .set_reasoning_text(reasoning_parts.join("\n"))
        .set_thinking_blocks(thinking_blocks);
    resp
}

/// Parses one Google Gemini `generateContent` JSON response into a [`ProviderStepResponse`] including `MAX_TOKENS` detection, thought separation, and `thoughtSignature` preservation.
///
/// # Arguments
///
/// - `&Value` - Decoded Gemini `generateContent` JSON payload.
///
/// # Returns
///
/// - `ProviderStepResponse` - Assistant text, reasoning text, tool calls with thought signatures, token counts, and truncation flags.
pub(crate) fn parse_gemini_response_detailed(parsed: &Value) -> ProviderStepResponse {
    let prompt_tok: u32 = parsed
        .pointer(JPTR_GEMINI_PROMPT_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let comp_tok: u32 = parsed
        .pointer(JPTR_GEMINI_CANDIDATE_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as u32;
    let cache_read_tok: u64 = parsed
        .pointer(JPTR_GEMINI_CACHED_TOKENS)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0);
    let finish_reason: String = parsed
        .pointer(JPTR_GEMINI_CANDIDATES_0_FINISH_REASON)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let was_truncated: bool = is_truncation_finish_reason(&finish_reason);
    let mut text_parts: Vec<String> = Vec::new();
    let mut reasoning_parts: Vec<String> = Vec::new();
    let mut calls: Vec<LlmToolCall> = Vec::new();
    if let Some(parts) = parsed
        .pointer(JPTR_GEMINI_CANDIDATES_0_PARTS)
        .and_then(|v: &Value| v.as_array())
    {
        for (idx, part) in parts.iter().enumerate() {
            let is_thought: bool = part
                .get(JKEY_THOUGHT)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            if let Some(txt) = part.get(JKEY_TEXT).and_then(|v: &Value| v.as_str()) {
                if is_thought {
                    if !txt.is_empty() {
                        reasoning_parts.push(txt.to_string());
                    }
                } else {
                    text_parts.push(txt.to_string());
                }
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
                let thought_sig: String = part
                    .get(JKEY_THOUGHT_SIGNATURE)
                    .or_else(|| part.get(JKEY_THOUGHT_SIGNATURE_SNAKE))
                    .or_else(|| fc.get(JKEY_THOUGHT_SIGNATURE))
                    .or_else(|| fc.get(JKEY_THOUGHT_SIGNATURE_SNAKE))
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !name.is_empty() {
                    let mut tc: LlmToolCall =
                        LlmToolCall::new(format!("gem-call-{idx}"), name, args);
                    if !thought_sig.is_empty() {
                        tc.set_thought_signature(thought_sig);
                    }
                    calls.push(tc);
                }
            }
        }
    }
    let reasoning_text: String = reasoning_parts.join("");
    let had_reasoning: bool = !reasoning_text.is_empty();
    let mut resp: ProviderStepResponse = ProviderStepResponse::default();
    let _: &mut ProviderStepResponse = resp
        .set_text(text_parts.join("\n"))
        .set_tool_calls(calls)
        .set_prompt_tokens(prompt_tok)
        .set_completion_tokens(comp_tok)
        .set_cache_read_tokens(cache_read_tok)
        .set_was_truncated(was_truncated)
        .set_finish_reason(finish_reason)
        .set_had_reasoning(had_reasoning)
        .set_reasoning_text(reasoning_text);
    resp
}

/// Parses one non-streaming provider JSON response across all four wire protocols into a [`ProviderStepResponse`].
///
/// # Arguments
///
/// - `ProviderWireApi` - Active provider wire protocol.
/// - `&Value` - Decoded upstream JSON response payload.
///
/// # Returns
///
/// - `ProviderStepResponse` - Assistant text, reasoning text, thinking blocks, tool calls, token counts, and truncation flags.
#[must_use]
pub(crate) fn parse_provider_response_detailed(
    wire_api: ProviderWireApi,
    parsed: &Value,
) -> ProviderStepResponse {
    match wire_api {
        ProviderWireApi::OpenAiChat => parse_openai_chat_response_detailed(parsed),
        ProviderWireApi::OpenAiResponses => parse_openai_responses_payload_detailed(parsed),
        ProviderWireApi::AnthropicMessages => parse_anthropic_response_detailed(parsed),
        ProviderWireApi::GeminiGenerateContent => parse_gemini_response_detailed(parsed),
    }
}

/// Parses a complete Server-Sent Events payload slice for `wire_api`, forwarding live `(is_reasoning, text)` chunks through `on_chunk`.
///
/// # Arguments
///
/// - `ProviderWireApi` - Active provider wire protocol.
/// - `&str` - Complete SSE text chunk or payload containing one or more `data:` lines.
/// - `&mut ChunkFn` - Unified live callback invoked with `(false, visible_chunk)` or `(true, reasoning_chunk)`.
///
/// # Returns
///
/// - `ProviderStepResponse` - Finalized accumulated response across text, reasoning, tool calls, token counts, and truncation flags.
#[must_use]
pub(crate) fn parse_sse_chunk_for_protocol<ChunkFn>(
    wire_api: ProviderWireApi,
    chunk: &str,
    on_chunk: &mut ChunkFn,
) -> ProviderStepResponse
where
    ChunkFn: FnMut(bool, &str),
{
    let mut parser: ProviderSseStreamParser = ProviderSseStreamParser::new(wire_api);
    parser.push_bytes(chunk.as_bytes(), on_chunk);
    parser.finish(on_chunk)
}

/// Reads an OpenAI/Anthropic/Gemini Server-Sent Events stream incrementally using lossy UTF-8 byte framing, invoking `on_chunk(is_reasoning, text)` live.
///
/// # Arguments
///
/// - `ProviderWireApi` - Active provider wire protocol.
/// - `R` - Buffered stream reader over the HTTP response body.
/// - `&AtomicBool` - Cancellation flag checked between SSE lines.
/// - `&mut ChunkFn` - Unified live callback invoked with `(false, visible_chunk)` or `(true, reasoning_chunk)`.
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Accumulated assistant text, reasoning text, thinking blocks, losslessly reassembled tool calls, token counts, and truncation flags.
#[cfg(not(target_arch = "wasm32"))]
fn read_provider_sse_stream_dispatch<R, ChunkFn>(
    wire_api: ProviderWireApi,
    reader: R,
    cancel_flag: &AtomicBool,
    on_chunk: &mut ChunkFn,
) -> Result<ProviderStepResponse, String>
where
    R: BufRead,
    ChunkFn: FnMut(bool, &str),
{
    let mut parser: ProviderSseStreamParser = ProviderSseStreamParser::new(wire_api);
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
        let line_cow: Cow<'_, str> = String::from_utf8_lossy(&raw_line);
        parser.push_line(line_cow.as_ref(), on_chunk);
    }
    Ok(parser.finish(on_chunk))
}

/// Reads an OpenAI/Anthropic/Gemini Server-Sent Events stream incrementally using lossy UTF-8 byte framing, streaming both visible Markdown deltas (`on_delta`) and model thinking/reasoning chunks (`on_reasoning`) live.
///
/// # Arguments
///
/// - `ProviderWireApi` - Active provider wire protocol.
/// - `R` - Buffered stream reader over the HTTP response body.
/// - `&AtomicBool` - Cancellation flag checked between SSE lines.
/// - `&mut DeltaFn` - Live delta callback invoked for each incoming visible Markdown text chunk.
/// - `&mut ReasoningFn` - Live reasoning callback invoked for each incoming model thinking/reasoning chunk.
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Accumulated assistant text, reasoning text, thinking blocks, losslessly reassembled tool calls, token counts, and truncation flags.
#[cfg(test)]
pub(crate) fn read_provider_sse_stream_with_reasoning<R, DeltaFn, ReasoningFn>(
    wire_api: ProviderWireApi,
    reader: R,
    cancel_flag: &AtomicBool,
    on_delta: &mut DeltaFn,
    on_reasoning: &mut ReasoningFn,
) -> Result<ProviderStepResponse, String>
where
    R: BufRead,
    DeltaFn: FnMut(&str),
    ReasoningFn: FnMut(&str),
{
    read_provider_sse_stream_dispatch(
        wire_api,
        reader,
        cancel_flag,
        &mut |is_reasoning: bool, slice: &str| {
            if is_reasoning {
                on_reasoning(slice);
            } else {
                on_delta(slice);
            }
        },
    )
}

/// Reads an OpenAI/Anthropic/Gemini Server-Sent Events stream incrementally using lossy UTF-8 byte framing, returning full [`ProviderStepResponse`] telemetry including `was_truncated`, `had_reasoning`, `reasoning_text`, and `thinking_blocks`.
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
/// - `Result<ProviderStepResponse, String>` - Accumulated assistant text, reasoning text, thinking blocks, losslessly reassembled tool calls, token counts, and truncation flags.
#[cfg(test)]
pub(crate) fn read_provider_sse_stream_detailed<R, DeltaFn>(
    wire_api: ProviderWireApi,
    reader: R,
    cancel_flag: &AtomicBool,
    on_delta: &mut DeltaFn,
) -> Result<ProviderStepResponse, String>
where
    R: BufRead,
    DeltaFn: FnMut(&str),
{
    read_provider_sse_stream_with_reasoning(
        wire_api,
        reader,
        cancel_flag,
        on_delta,
        &mut |_: &str| {},
    )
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
#[cfg(test)]
pub(crate) fn read_provider_sse_stream<R, DeltaFn>(
    wire_api: ProviderWireApi,
    reader: R,
    cancel_flag: &AtomicBool,
    on_delta: &mut DeltaFn,
) -> Result<(String, Vec<LlmToolCall>, u32, u32), String>
where
    R: BufRead,
    DeltaFn: FnMut(&str),
{
    let resp: ProviderStepResponse =
        read_provider_sse_stream_detailed(wire_api, reader, cancel_flag, on_delta)?;
    Ok((
        resp.get_text().clone(),
        resp.get_tool_calls().clone(),
        resp.get_prompt_tokens(),
        resp.get_completion_tokens(),
    ))
}

/// Appends one or more Anthropic content blocks under `role`, coalescing adjacent same-role messages (converting plain string content to block arrays when needed) to strictly enforce Anthropic alternating-role validity.
///
/// # Arguments
///
/// - `&mut Vec<Value>` - Outgoing Anthropic `messages` JSON array.
/// - `&str` - Anthropic role string (`"user"` or `"assistant"`).
/// - `Vec<Value>` - Ordered content blocks to append.
/// - `bool` - When `true` and creating a new message containing a single `"text"` block, emits a plain string `content` for concise payloads.
fn append_anthropic_role_blocks(
    wire_msgs: &mut Vec<Value>,
    role: &str,
    new_blocks: Vec<Value>,
    prefer_string_if_single_text: bool,
) {
    if new_blocks.is_empty() {
        return;
    }
    if let Some(prev) = wire_msgs.last_mut()
        && prev.get(JKEY_ROLE).and_then(|v: &Value| v.as_str()) == Some(role)
        && let Some(prev_content) = prev.get_mut(JKEY_CONTENT)
    {
        if let Some(arr) = prev_content.as_array_mut() {
            arr.extend(new_blocks);
            return;
        }
        if let Some(prev_text) = prev_content.as_str() {
            let mut merged: Vec<Value> = Vec::with_capacity(new_blocks.len() + 1);
            if !prev_text.is_empty() {
                merged.push(json_obj(vec![
                    (JKEY_TYPE, jstr(JVAL_TEXT)),
                    (JKEY_TEXT, jstr(prev_text)),
                ]));
            }
            merged.extend(new_blocks);
            *prev_content = Value::Array(merged);
            return;
        }
    }
    if prefer_string_if_single_text
        && new_blocks.len() == 1
        && new_blocks[0]
            .get(JKEY_TYPE)
            .and_then(|v: &Value| v.as_str())
            == Some(JVAL_TEXT)
        && let Some(txt) = new_blocks[0]
            .get(JKEY_TEXT)
            .and_then(|v: &Value| v.as_str())
    {
        wire_msgs.push(json_obj(vec![
            (JKEY_ROLE, jstr(role)),
            (JKEY_CONTENT, jstr(txt)),
        ]));
        return;
    }
    wire_msgs.push(json_obj(vec![
        (JKEY_ROLE, jstr(role)),
        (JKEY_CONTENT, Value::Array(new_blocks)),
    ]));
}

/// Constructs Anthropic's `{ "type": "ephemeral" }` prompt cache-control object.
///
/// # Returns
///
/// - `Value` - Ephemeral `cache_control` JSON object.
fn ephemeral_cache_control() -> Value {
    json_obj(vec![(JKEY_TYPE, jstr(JVAL_EPHEMERAL))])
}

/// Folds `bytes` into a running 64-bit FNV-1a hash value for deterministic cross-platform cache keys.
///
/// # Arguments
///
/// - `u64` - Current hash state.
/// - `&[u8]` - Byte slice to absorb.
///
/// # Returns
///
/// - `u64` - Updated 64-bit FNV-1a digest.
fn fnv1a_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes.iter() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Computes the base 64-bit FNV-1a prompt cache seed digest from the model ID and leading static system (or first user) message.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Active model provider profile.
/// - `&[LlmChatMessage]` - Ordered conversation message sequence.
///
/// # Returns
///
/// - `Option<u64>` - Base digest, or `None` when `messages` has neither system nor user content.
#[must_use]
fn derive_prompt_cache_key_seed(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
) -> Option<u64> {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    hash = fnv1a_update(hash, profile.get_model_id().as_bytes());
    hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
    if let Some(first_sys) = messages
        .first()
        .filter(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::System)
    {
        hash = fnv1a_update(hash, first_sys.get_content().as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_RECORD);
        Some(hash)
    } else if let Some(first_user) = messages
        .iter()
        .find(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::User)
    {
        let normalized_user: String = first_user
            .get_content()
            .replace(LIVE_SCREEN_SHARE_USER_HINT, "")
            .replace(LIVE_CAMERA_USER_HINT, "");
        Some(fnv1a_update(hash, normalized_user.trim().as_bytes()))
    } else {
        None
    }
}

/// Derives a deterministic, thread-stable OpenAI `prompt_cache_key` from the model ID, static leading system prefix, and initial user turn.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Active model provider profile.
/// - `&[LlmChatMessage]` - Ordered conversation message sequence.
///
/// # Returns
///
/// - `String` - Deterministic `euv-agent-<hex>` routing key, or empty string when `messages` has no system or user content.
#[must_use]
pub(crate) fn derive_prompt_cache_key(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
) -> String {
    match derive_prompt_cache_key_seed(profile, messages) {
        Some(hash) => format!("{PROMPT_CACHE_KEY_PREFIX}{hash:016x}"),
        None => String::new(),
    }
}

/// Derives an epoch-scoped OpenAI `prompt_cache_key` mixing `prompt_epoch` and `prefix_fingerprint` into the base seed digest so compaction-boundary refreshes rotate cleanly into a new routing key while turns inside one window stay identical.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Active model provider profile.
/// - `&[LlmChatMessage]` - Ordered conversation message sequence.
/// - `u64` - Active 1-based frozen prompt epoch.
/// - `u64` - 64-bit FNV-1a digest over the frozen system prompt and canonical tool schemas.
///
/// # Returns
///
/// - `String` - Epoch-scoped `euv-agent-<hex>` routing key, or empty string when `messages` has no seed content.
#[must_use]
pub(crate) fn derive_prompt_cache_key_for_epoch(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
    prompt_epoch: u64,
    prefix_fingerprint: u64,
) -> String {
    derive_prompt_cache_key_for_epoch_and_thread(
        profile,
        messages,
        prompt_epoch,
        prefix_fingerprint,
        "",
    )
}

/// Derives an epoch- and optional thread-scoped OpenAI `prompt_cache_key` mixing `prompt_epoch`, `prefix_fingerprint`, and non-empty `thread_id` into the base seed digest so concurrent threads avoid replica-spill collisions while parent and snapshot-sharing sub-agents share one key.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Active model provider profile.
/// - `&[LlmChatMessage]` - Ordered conversation message sequence.
/// - `u64` - Active 1-based frozen prompt epoch.
/// - `u64` - 64-bit FNV-1a digest over the frozen system prompt and canonical tool schemas.
/// - `&str` - Optional owning thread identifier (empty omits thread scoping).
///
/// # Returns
///
/// - `String` - Scoped `euv-agent-<hex>` routing key, or empty string when `messages` has no seed content.
#[must_use]
pub(crate) fn derive_prompt_cache_key_for_epoch_and_thread(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
    prompt_epoch: u64,
    prefix_fingerprint: u64,
    thread_id: &str,
) -> String {
    let Some(base_hash) = derive_prompt_cache_key_seed(profile, messages) else {
        return String::new();
    };
    let mut hash: u64 = fnv1a_update(base_hash, CACHE_KEY_SEP_EPOCH);
    hash = fnv1a_update(hash, &prompt_epoch.to_le_bytes());
    hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
    hash = fnv1a_update(hash, &prefix_fingerprint.to_le_bytes());
    let trimmed_thread: &str = thread_id.trim();
    if !trimmed_thread.is_empty() {
        hash = fnv1a_update(hash, CACHE_KEY_SEP_THREAD);
        hash = fnv1a_update(hash, trimmed_thread.as_bytes());
    }
    format!("{PROMPT_CACHE_KEY_PREFIX}{hash:016x}")
}

/// Appends any non-image plain-text attachment extracts cleanly onto a user message's text body.
///
/// # Arguments
///
/// - `&str` - Primary user message text.
/// - `&[LlmMediaAttachment]` - Message attachments list.
///
/// # Returns
///
/// - `String` - Combined text preserving primary prompt followed by any non-image text extracts.
pub(crate) fn format_user_text_with_non_image_attachments(
    content: &str,
    attachments: &[LlmMediaAttachment],
) -> String {
    let mut out: String = content.to_string();
    for att in attachments.iter() {
        if att.is_image() {
            continue;
        }
        let label: &str = if att.get_filename().trim().is_empty() {
            att.get_mime_type().trim()
        } else {
            att.get_filename().trim()
        };
        let extract: &str = att.get_text_extract().trim();
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        if extract.is_empty() {
            let mime: &str = att.get_mime_type().trim();
            out.push_str(&format!(
                "[Attachment: {label} ({mime}; empty or binary file)]"
            ));
        } else {
            out.push_str(&format!("[Attachment: {label}]\n{extract}"));
        }
    }
    out
}

/// Strips any accidental `data:<mime>;base64,` prefix and trims whitespace from a base64 attachment string.
///
/// # Arguments
///
/// - `&str` - Raw base64 or inline data URI string from [`LlmMediaAttachment`].
///
/// # Returns
///
/// - `&str` - Clean RFC 4648 base64 payload slice without any data URI prefix.
#[must_use]
fn clean_attachment_base64(raw: &str) -> &str {
    let trimmed: &str = raw.trim();
    if trimmed.starts_with(LLM_DATA_URI_PREFIX)
        && let Some(idx) = trimmed.find(LLM_DATA_URI_BASE64_SEP)
    {
        return trimmed[idx + LLM_DATA_URI_BASE64_SEP.len()..].trim();
    }
    trimmed
}

/// Formats a normalized single-prefix `data:<mime>;base64,<payload>` URI from `att`.
///
/// # Arguments
///
/// - `&LlmMediaAttachment` - Multimodal image attachment.
///
/// # Returns
///
/// - `String` - Clean inline base64 data URI guaranteed never to double-prefix `data:`.
#[must_use]
fn normalized_attachment_data_uri(att: &LlmMediaAttachment) -> String {
    let mime: &str = att.get_mime_type().trim();
    let payload: &str = clean_attachment_base64(att.get_base64_data());
    format!("data:{mime};base64,{payload}")
}

/// Appends a live vision context hint onto `msg` if not already present.
///
/// # Arguments
///
/// - `&mut LlmChatMessage` - Target trailing user message.
/// - `&str` - Context hint sentence to append.
fn ensure_user_message_vision_hint(msg: &mut LlmChatMessage, hint: &str) {
    if msg.get_content().contains(hint) {
        return;
    }
    let next_content: String = if msg.get_content().trim().is_empty() {
        hint.to_string()
    } else {
        format!("{}\n\n{hint}", msg.get_content())
    };
    let _: &mut LlmChatMessage = msg.set_content(next_content);
}

/// Resolves a fresh live vision frame for `source` from the engine cache or native OS capture when enabled.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine holding cached live vision frames.
/// - `VisionCaptureSource` - Target live capture source (`Screen` or `Camera`).
/// - `CameraFacing` - Active camera lens facing (used when `source == VisionCaptureSource::Camera`).
/// - `bool` - When `true`, attempts a fresh native OS capture if no fresh cached frame exists.
///
/// # Returns
///
/// - `Option<LiveVisionFrame>` - Resolved fresh or cached live vision frame when available.
#[must_use]
fn resolve_active_vision_frame(
    engine: &AgentRuntimeEngine,
    source: VisionCaptureSource,
    facing: CameraFacing,
    allow_native_capture: bool,
) -> Option<LiveVisionFrame> {
    let cached: Option<LiveVisionFrame> = engine.latest_vision_frame(source);
    let now_secs: u64 = current_runtime_epoch_secs();
    let cached_is_fresh: bool = cached.as_ref().is_some_and(|frame: &LiveVisionFrame| {
        let facing_ok: bool = match source {
            VisionCaptureSource::Camera => frame.try_get_facing() == Some(facing),
            VisionCaptureSource::Screen => true,
        };
        let ts: u64 = frame.get_captured_at_epoch_secs();
        let age_ok: bool =
            ts == 0 || now_secs.saturating_sub(ts) <= VISION_FRAME_FRESH_MAX_AGE_SECS;
        facing_ok && age_ok
    });
    if cached_is_fresh {
        return cached;
    }
    if allow_native_capture {
        let fresh_res: Result<LiveVisionFrame, String> = match source {
            VisionCaptureSource::Screen => capture_live_screen_frame(),
            VisionCaptureSource::Camera => capture_live_camera_frame(facing),
        };
        if let Ok(fresh) = fresh_res {
            engine.store_live_vision_frame(fresh.clone());
            return Some(fresh);
        }
    }
    cached
}

/// Attaches a single live vision source frame onto `last_user` if not already attached, ensuring the corresponding vision context hint is present.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine supplying cached frames.
/// - `&mut LlmChatMessage` - Trailing user message to enrich.
/// - `VisionCaptureSource` - Vision capture source (`Screen` or `Camera`).
/// - `CameraFacing` - Active camera lens facing.
/// - `&str` - Lowercase attachment filename prefix identifying this source.
/// - `&str` - Context hint sentence to append.
/// - `bool` - When `true`, attempts a fresh native capture if cache is missing or stale.
///
/// # Returns
///
/// - `bool` - `true` when a new image attachment was appended onto `last_user`.
fn attach_live_vision_source_if_missing(
    engine: &AgentRuntimeEngine,
    last_user: &mut LlmChatMessage,
    source: VisionCaptureSource,
    facing: CameraFacing,
    file_prefix: &str,
    hint: &str,
    allow_native_capture: bool,
) -> bool {
    let has_att: bool = last_user
        .get_attachments()
        .iter()
        .any(|att: &LlmMediaAttachment| {
            att.is_image()
                && att
                    .get_filename()
                    .to_ascii_lowercase()
                    .starts_with(file_prefix)
        });
    if has_att {
        ensure_user_message_vision_hint(last_user, hint);
        return false;
    }
    let Some(frame) = resolve_active_vision_frame(engine, source, facing, allow_native_capture)
    else {
        return false;
    };
    let att: LlmMediaAttachment = frame.to_llm_media_attachment();
    let mut next_atts: Vec<LlmMediaAttachment> = last_user.get_attachments().clone();
    next_atts.push(att);
    let _: &mut LlmChatMessage = last_user.set_attachments(next_atts);
    ensure_user_message_vision_hint(last_user, hint);
    true
}

/// Ensures the trailing user message in `convo` carries active live Screen Share and/or Camera image attachments and context hints.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine supplying live vision consent and cached frames.
/// - `&mut [LlmChatMessage]` - Mutable conversation message slice whose trailing `User` turn will be enriched.
/// - `bool` - When `true`, captures a fresh native frame on the current background thread if the cache is empty or stale.
///
/// # Returns
///
/// - `usize` - Number of newly attached live vision image attachments appended to the trailing user message.
pub(crate) fn attach_active_live_vision_frames_to_convo(
    engine: &AgentRuntimeEngine,
    convo: &mut [LlmChatMessage],
    allow_native_capture: bool,
) -> usize {
    let perms: VisionSessionPermissions = engine.vision_permissions();
    if !perms.get_screen_share_enabled() && !perms.get_camera_enabled() {
        return 0;
    }
    let Some(last_user) = convo
        .iter_mut()
        .rev()
        .find(|msg: &&mut LlmChatMessage| msg.get_role() == LlmMessageRole::User)
    else {
        return 0;
    };
    let mut added: usize = 0;
    if perms.get_screen_share_enabled()
        && attach_live_vision_source_if_missing(
            engine,
            last_user,
            VisionCaptureSource::Screen,
            perms.get_camera_facing(),
            LLM_VISION_FILE_PREFIX_SCREEN,
            LIVE_SCREEN_SHARE_USER_HINT,
            allow_native_capture,
        )
    {
        added = added.saturating_add(1);
    }
    if perms.get_camera_enabled()
        && attach_live_vision_source_if_missing(
            engine,
            last_user,
            VisionCaptureSource::Camera,
            perms.get_camera_facing(),
            LLM_VISION_FILE_PREFIX_CAMERA,
            LIVE_CAMERA_USER_HINT,
            allow_native_capture,
        )
    {
        added = added.saturating_add(1);
    }
    added
}

/// Attaches `"cache_control": { "type": "ephemeral" }` to the last cache-eligible content block of an Anthropic wire message (skipping empty/whitespace-only text and thinking blocks), promoting non-empty plain string `content` to a single-block array when needed.
///
/// # Arguments
///
/// - `&mut Value` - Mutable Anthropic wire message JSON object.
fn attach_anthropic_message_cache_control(msg: &mut Value) {
    let Some(content_val) = msg.get_mut(JKEY_CONTENT) else {
        return;
    };
    if let Some(arr) = content_val.as_array_mut() {
        if let Some(target_block) = arr.iter_mut().rev().find(|block: &&mut Value| {
            let Some(obj) = block.as_object() else {
                return false;
            };
            match obj.get(JKEY_TYPE).and_then(Value::as_str) {
                Some(JVAL_TEXT) => obj
                    .get(JKEY_TEXT)
                    .and_then(Value::as_str)
                    .is_some_and(|txt: &str| !txt.trim().is_empty()),
                Some(JVAL_THINKING) | Some(JVAL_REDACTED_THINKING) | None => false,
                Some(_) => true,
            }
        }) && let Some(obj) = target_block.as_object_mut()
        {
            let _: Option<Value> =
                obj.insert(JKEY_CACHE_CONTROL.to_string(), ephemeral_cache_control());
        }
        return;
    }
    if let Some(txt) = content_val.as_str() {
        if txt.trim().is_empty() {
            return;
        }
        let block: Value = json_obj(vec![
            (JKEY_TYPE, jstr(JVAL_TEXT)),
            (JKEY_TEXT, jstr(txt)),
            (JKEY_CACHE_CONTROL, ephemeral_cache_control()),
        ]);
        *content_val = Value::Array(vec![block]);
    }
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
pub(crate) fn build_provider_request_payload(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
    tools: &[Value],
    request_stream: bool,
) -> (String, Value) {
    build_provider_request_payload_with_epoch(profile, messages, tools, request_stream, None)
}

/// Builds the wire-protocol endpoint URL and JSON request payload for a single LLM completion step, optionally scoping `prompt_cache_key` to `(prompt_epoch, prefix_fingerprint)`.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile specifying wire protocol, endpoint base URL, and generation parameters.
/// - `&[LlmChatMessage]` - Ordered conversation history including system instructions, user turns, assistant tool calls, and tool outputs.
/// - `&[Value]` - OpenAI-style function tool schemas available to the model.
/// - `bool` - Whether SSE streaming fields or endpoint variants should be enabled.
/// - `Option<PromptEpochCacheKeyMeta>` - Optional `(prompt_epoch, prefix_fingerprint)` mixed into `prompt_cache_key`.
///
/// # Returns
///
/// - `(String, Value)` - Target HTTP endpoint URL and serialized JSON request payload.
#[must_use]
pub(crate) fn build_provider_request_payload_with_epoch(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
    tools: &[Value],
    request_stream: bool,
    epoch_meta: Option<PromptEpochCacheKeyMeta>,
) -> (String, Value) {
    build_provider_request_payload_with_scope(
        profile,
        messages,
        tools,
        request_stream,
        epoch_meta,
        None,
    )
}

/// Builds the wire-protocol endpoint URL and JSON request payload for a single LLM completion step, optionally scoping `prompt_cache_key` to `(prompt_epoch, prefix_fingerprint)` and `thread_id`.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile specifying wire protocol, endpoint base URL, and generation parameters.
/// - `&[LlmChatMessage]` - Ordered conversation history including system instructions, user turns, assistant tool calls, and tool outputs.
/// - `&[Value]` - OpenAI-style function tool schemas available to the model.
/// - `bool` - Whether SSE streaming fields or endpoint variants should be enabled.
/// - `Option<PromptEpochCacheKeyMeta>` - Optional `(prompt_epoch, prefix_fingerprint)` mixed into `prompt_cache_key`.
/// - `Option<&str>` - Optional owning thread identifier mixed into `prompt_cache_key`.
///
/// # Returns
///
/// - `(String, Value)` - Target HTTP endpoint URL and serialized JSON request payload.
#[must_use]
pub(crate) fn build_provider_request_payload_with_scope(
    profile: &ModelProviderProfile,
    messages: &[LlmChatMessage],
    tools: &[Value],
    request_stream: bool,
    epoch_meta: Option<PromptEpochCacheKeyMeta>,
    thread_id: Option<&str>,
) -> (String, Value) {
    let base: String = profile.normalized_base_url();
    let cache_key: String = match epoch_meta {
        Some((epoch, fingerprint)) if epoch > 0 => derive_prompt_cache_key_for_epoch_and_thread(
            profile,
            messages,
            epoch,
            fingerprint,
            thread_id.unwrap_or(""),
        ),
        _ => derive_prompt_cache_key(profile, messages),
    };
    let (url, mut payload): (String, Value) = match profile.get_wire_api() {
        ProviderWireApi::OpenAiChat => {
            let mut wire_msgs: Vec<Value> = Vec::with_capacity(messages.len());
            let mut non_leading_start: usize = 0;
            if let Some(first_sys) = messages
                .first()
                .filter(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::System)
            {
                let first_text: &str = first_sys.get_content().as_str();
                if !first_text.trim().is_empty() {
                    wire_msgs.push(json_obj(vec![
                        (JKEY_ROLE, jstr(JVAL_SYSTEM)),
                        (JKEY_CONTENT, jstr(first_text)),
                    ]));
                }
                non_leading_start = 1;
                let mut trailing_sys_parts: Vec<&str> = Vec::new();
                while non_leading_start < messages.len()
                    && messages[non_leading_start].get_role() == LlmMessageRole::System
                {
                    let content: &str = messages[non_leading_start].get_content().as_str();
                    if !content.trim().is_empty() {
                        trailing_sys_parts.push(content);
                    }
                    non_leading_start += 1;
                }
                if !trailing_sys_parts.is_empty() {
                    let merged_dynamic: String = trailing_sys_parts.join("\n\n");
                    wire_msgs.push(json_obj(vec![
                        (JKEY_ROLE, jstr(JVAL_SYSTEM)),
                        (JKEY_CONTENT, jstr(&merged_dynamic)),
                    ]));
                }
            }
            for m in messages[non_leading_start..].iter() {
                let encoded: Value = match m.get_role() {
                    LlmMessageRole::System => json_obj(vec![
                        (JKEY_ROLE, jstr(JVAL_SYSTEM)),
                        (JKEY_CONTENT, jstr(m.get_content())),
                    ]),
                    LlmMessageRole::User => {
                        let combined_text: String = format_user_text_with_non_image_attachments(
                            m.get_content(),
                            m.get_attachments(),
                        );
                        let image_atts: Vec<&LlmMediaAttachment> = m
                            .get_attachments()
                            .iter()
                            .filter(|att: &&LlmMediaAttachment| att.is_image())
                            .collect();
                        if image_atts.is_empty() {
                            json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_USER)),
                                (JKEY_CONTENT, jstr(&combined_text)),
                            ])
                        } else {
                            let mut parts: Vec<Value> = Vec::with_capacity(image_atts.len() + 1);
                            if !combined_text.is_empty() {
                                parts.push(json_obj(vec![
                                    (JKEY_TYPE, jstr(JVAL_TEXT)),
                                    (JKEY_TEXT, jstr(&combined_text)),
                                ]));
                            }
                            for att in image_atts.into_iter() {
                                let uri: String = normalized_attachment_data_uri(att);
                                parts.push(json_obj(vec![
                                    (JKEY_TYPE, jstr(JVAL_IMAGE_URL)),
                                    (JKEY_IMAGE_URL, json_obj(vec![(JKEY_URL, jstr(&uri))])),
                                ]));
                            }
                            json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_USER)),
                                (JKEY_CONTENT, Value::Array(parts)),
                            ])
                        }
                    }
                    LlmMessageRole::Assistant => {
                        let mut entries: Vec<(&str, Value)> = vec![
                            (JKEY_ROLE, jstr(JVAL_ASSISTANT)),
                            (JKEY_CONTENT, jstr(m.get_content())),
                        ];
                        if !m.get_reasoning_content().is_empty() {
                            entries.push((JKEY_REASONING_CONTENT, jstr(m.get_reasoning_content())));
                        }
                        if !m.get_tool_calls().is_empty() {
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
                            entries.push((JKEY_TOOL_CALLS, Value::Array(tc_json)));
                        }
                        json_obj(entries)
                    }
                    LlmMessageRole::Tool => json_obj(vec![
                        (JKEY_ROLE, jstr(JVAL_TOOL)),
                        (JKEY_TOOL_CALL_ID, jstr(m.get_tool_call_id())),
                        (JKEY_CONTENT, jstr(m.get_content())),
                    ]),
                };
                wire_msgs.push(encoded);
            }
            let mut body_entries: Vec<(&str, Value)> = vec![
                (JKEY_MODEL, jstr(profile.get_model_id())),
                (JKEY_MESSAGES, Value::Array(wire_msgs)),
            ];
            if !tools.is_empty() {
                body_entries.push((JKEY_TOOLS, Value::Array(tools.to_vec())));
            }
            if !cache_key.is_empty() {
                body_entries.push((JKEY_PROMPT_CACHE_KEY, jstr(&cache_key)));
            }
            (format!("{base}/chat/completions"), json_obj(body_entries))
        }
        ProviderWireApi::OpenAiResponses => {
            let mut input_items: Vec<Value> = Vec::new();
            let mut instructions_parts: Vec<String> = Vec::new();
            let leading_sys_end: usize = messages
                .iter()
                .take_while(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::System)
                .count();
            for m in messages[..leading_sys_end].iter() {
                instructions_parts.push(m.get_content().clone());
            }
            for m in messages[leading_sys_end..].iter() {
                match m.get_role() {
                    LlmMessageRole::System => {
                        if !m.get_content().trim().is_empty() {
                            input_items.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_DEVELOPER)),
                                (JKEY_CONTENT, jstr(m.get_content())),
                            ]));
                        }
                    }
                    LlmMessageRole::User => {
                        let combined_text: String = format_user_text_with_non_image_attachments(
                            m.get_content(),
                            m.get_attachments(),
                        );
                        let image_atts: Vec<&LlmMediaAttachment> = m
                            .get_attachments()
                            .iter()
                            .filter(|att: &&LlmMediaAttachment| att.is_image())
                            .collect();
                        if image_atts.is_empty() {
                            input_items.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_USER)),
                                (JKEY_CONTENT, jstr(&combined_text)),
                            ]));
                        } else {
                            let mut parts: Vec<Value> = Vec::with_capacity(image_atts.len() + 1);
                            if !combined_text.is_empty() {
                                parts.push(json_obj(vec![
                                    (JKEY_TYPE, jstr(JVAL_INPUT_TEXT)),
                                    (JKEY_TEXT, jstr(&combined_text)),
                                ]));
                            }
                            for att in image_atts.into_iter() {
                                let uri: String = normalized_attachment_data_uri(att);
                                parts.push(json_obj(vec![
                                    (JKEY_TYPE, jstr(JVAL_INPUT_IMAGE)),
                                    (JKEY_IMAGE_URL, jstr(&uri)),
                                ]));
                            }
                            input_items.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_USER)),
                                (JKEY_CONTENT, Value::Array(parts)),
                            ]));
                        }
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
            ];
            if !resp_tools.is_empty() {
                body_entries.push((JKEY_TOOLS, Value::Array(resp_tools)));
            }
            if !instructions_parts.is_empty() {
                body_entries.push((JKEY_INSTRUCTIONS, jstr(&instructions_parts.join("\n\n"))));
            }
            if !cache_key.is_empty() {
                body_entries.push((JKEY_PROMPT_CACHE_KEY, jstr(&cache_key)));
            }
            (format!("{base}/responses"), json_obj(body_entries))
        }
        ProviderWireApi::AnthropicMessages => {
            let mut sys_parts: Vec<String> = Vec::new();
            let mut wire_msgs: Vec<Value> = Vec::new();
            let leading_sys_end: usize = messages
                .iter()
                .take_while(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::System)
                .count();
            for m in messages[..leading_sys_end].iter() {
                sys_parts.push(m.get_content().clone());
            }
            for m in messages[leading_sys_end..].iter() {
                match m.get_role() {
                    LlmMessageRole::System => {
                        if !m.get_content().trim().is_empty() {
                            let note_text: String = format!(
                                "{SYSTEM_NOTE_OPEN_TAG}\n{}\n{SYSTEM_NOTE_CLOSE_TAG}",
                                m.get_content()
                            );
                            let note_block: Value = json_obj(vec![
                                (JKEY_TYPE, jstr(JVAL_TEXT)),
                                (JKEY_TEXT, jstr(&note_text)),
                            ]);
                            append_anthropic_role_blocks(
                                &mut wire_msgs,
                                JVAL_USER,
                                vec![note_block],
                                false,
                            );
                        }
                    }
                    LlmMessageRole::User => {
                        let combined_text: String = format_user_text_with_non_image_attachments(
                            m.get_content(),
                            m.get_attachments(),
                        );
                        let image_atts: Vec<&LlmMediaAttachment> = m
                            .get_attachments()
                            .iter()
                            .filter(|att: &&LlmMediaAttachment| att.is_image())
                            .collect();
                        let mut blocks: Vec<Value> = Vec::with_capacity(image_atts.len() + 1);
                        for att in image_atts.iter() {
                            let clean_b64: &str = clean_attachment_base64(att.get_base64_data());
                            blocks.push(json_obj(vec![
                                (JKEY_TYPE, jstr(JVAL_IMAGE)),
                                (
                                    JKEY_SOURCE,
                                    json_obj(vec![
                                        (JKEY_TYPE, jstr(JVAL_BASE64)),
                                        (JKEY_MEDIA_TYPE, jstr(att.get_mime_type().trim())),
                                        (JKEY_DATA, jstr(clean_b64)),
                                    ]),
                                ),
                            ]));
                        }
                        if !combined_text.is_empty() || blocks.is_empty() {
                            blocks.push(json_obj(vec![
                                (JKEY_TYPE, jstr(JVAL_TEXT)),
                                (JKEY_TEXT, jstr(&combined_text)),
                            ]));
                        }
                        append_anthropic_role_blocks(&mut wire_msgs, JVAL_USER, blocks, false);
                    }
                    LlmMessageRole::Assistant => {
                        let mut blocks: Vec<Value> = Vec::new();
                        for tb in m.get_thinking_blocks().iter() {
                            if tb.get_kind().as_str() == THINKING_BLOCK_KIND_REDACTED {
                                if !tb.get_data().is_empty() {
                                    blocks.push(json_obj(vec![
                                        (JKEY_TYPE, jstr(JVAL_REDACTED_THINKING)),
                                        (JKEY_DATA, jstr(tb.get_data())),
                                    ]));
                                }
                            } else if !tb.get_thinking().is_empty()
                                || !tb.get_signature().is_empty()
                            {
                                let mut t_entries: Vec<(&str, Value)> = vec![
                                    (JKEY_TYPE, jstr(JVAL_THINKING)),
                                    (JKEY_THINKING, jstr(tb.get_thinking())),
                                ];
                                if !tb.get_signature().is_empty() {
                                    t_entries.push((JKEY_SIGNATURE, jstr(tb.get_signature())));
                                }
                                blocks.push(json_obj(t_entries));
                            }
                        }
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
                        if !blocks.is_empty() {
                            append_anthropic_role_blocks(
                                &mut wire_msgs,
                                JVAL_ASSISTANT,
                                blocks,
                                true,
                            );
                        }
                    }
                    LlmMessageRole::Tool => {
                        let tool_block: Value = json_obj(vec![
                            (JKEY_TYPE, jstr(JVAL_TOOL_RESULT)),
                            (JKEY_TOOL_USE_ID, jstr(m.get_tool_call_id())),
                            (JKEY_CONTENT, jstr(m.get_content())),
                        ]);
                        append_anthropic_role_blocks(
                            &mut wire_msgs,
                            JVAL_USER,
                            vec![tool_block],
                            false,
                        );
                    }
                }
            }
            let user_msg_indices: Vec<usize> = wire_msgs
                .iter()
                .enumerate()
                .filter_map(|(idx, msg): (usize, &Value)| {
                    if msg.get(JKEY_ROLE).and_then(|v: &Value| v.as_str()) == Some(JVAL_USER) {
                        Some(idx)
                    } else {
                        None
                    }
                })
                .collect();
            if user_msg_indices.len() >= 2 {
                let penultimate_idx: usize = user_msg_indices[user_msg_indices.len() - 2];
                attach_anthropic_message_cache_control(&mut wire_msgs[penultimate_idx]);
            }
            if let Some(&latest_idx) = user_msg_indices.last() {
                attach_anthropic_message_cache_control(&mut wire_msgs[latest_idx]);
            }
            let mut anth_tools: Vec<Value> = tools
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
            if let Some(last_tool) = anth_tools.last_mut()
                && let Some(obj) = last_tool.as_object_mut()
            {
                let _: Option<Value> =
                    obj.insert(JKEY_CACHE_CONTROL.to_string(), ephemeral_cache_control());
            }
            let mut body_entries: Vec<(&str, Value)> = vec![
                (JKEY_MODEL, jstr(profile.get_model_id())),
                (JKEY_MESSAGES, Value::Array(wire_msgs)),
            ];
            if !anth_tools.is_empty() {
                body_entries.push((JKEY_TOOLS, Value::Array(anth_tools)));
            }
            if !sys_parts.is_empty() {
                let mut sys_blocks: Vec<Value> = vec![json_obj(vec![
                    (JKEY_TYPE, jstr(JVAL_TEXT)),
                    (JKEY_TEXT, jstr(&sys_parts[0])),
                ])];
                if sys_parts.len() > 1 {
                    let extra_sys_text: String = sys_parts[1..].join("\n\n");
                    if !extra_sys_text.trim().is_empty() {
                        sys_blocks.push(json_obj(vec![
                            (JKEY_TYPE, jstr(JVAL_TEXT)),
                            (JKEY_TEXT, jstr(&extra_sys_text)),
                        ]));
                    }
                }
                if let Some(last_sys) = sys_blocks.iter_mut().rev().find(|blk: &&mut Value| {
                    blk.get(JKEY_TEXT)
                        .and_then(Value::as_str)
                        .is_some_and(|s: &str| !s.trim().is_empty())
                }) && let Some(obj) = last_sys.as_object_mut()
                {
                    let _: Option<Value> =
                        obj.insert(JKEY_CACHE_CONTROL.to_string(), ephemeral_cache_control());
                }
                body_entries.push((JKEY_SYSTEM, Value::Array(sys_blocks)));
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
            let leading_sys_end: usize = messages
                .iter()
                .take_while(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::System)
                .count();
            for m in messages[..leading_sys_end].iter() {
                sys_parts.push(m.get_content().clone());
            }
            for m in messages[leading_sys_end..].iter() {
                match m.get_role() {
                    LlmMessageRole::System => {
                        if !m.get_content().trim().is_empty() {
                            let note_text: String = format!(
                                "{SYSTEM_NOTE_OPEN_TAG}\n{}\n{SYSTEM_NOTE_CLOSE_TAG}",
                                m.get_content()
                            );
                            let note_part: Value = json_obj(vec![(JKEY_TEXT, jstr(&note_text))]);
                            let merged: bool = if let Some(prev) = contents.last_mut()
                                && prev.get(JKEY_ROLE).and_then(|v: &Value| v.as_str())
                                    == Some(JVAL_USER)
                                && let Some(parts) = prev
                                    .get_mut(JKEY_PARTS)
                                    .and_then(|v: &mut Value| v.as_array_mut())
                            {
                                parts.push(note_part.clone());
                                true
                            } else {
                                false
                            };
                            if !merged {
                                contents.push(json_obj(vec![
                                    (JKEY_ROLE, jstr(JVAL_USER)),
                                    (JKEY_PARTS, Value::Array(vec![note_part])),
                                ]));
                            }
                        }
                    }
                    LlmMessageRole::User => {
                        let combined_text: String = format_user_text_with_non_image_attachments(
                            m.get_content(),
                            m.get_attachments(),
                        );
                        let image_atts: Vec<&LlmMediaAttachment> = m
                            .get_attachments()
                            .iter()
                            .filter(|att: &&LlmMediaAttachment| att.is_image())
                            .collect();
                        let mut new_parts: Vec<Value> = Vec::with_capacity(image_atts.len() + 1);
                        if !combined_text.is_empty() || image_atts.is_empty() {
                            new_parts.push(json_obj(vec![(JKEY_TEXT, jstr(&combined_text))]));
                        }
                        for att in image_atts.into_iter() {
                            let clean_b64: &str = clean_attachment_base64(att.get_base64_data());
                            new_parts.push(json_obj(vec![(
                                JKEY_INLINE_DATA,
                                json_obj(vec![
                                    (JKEY_MIME_TYPE_CAMEL, jstr(att.get_mime_type().trim())),
                                    (JKEY_DATA, jstr(clean_b64)),
                                ]),
                            )]));
                        }
                        let merged: bool = if let Some(prev) = contents.last_mut()
                            && prev.get(JKEY_ROLE).and_then(|v: &Value| v.as_str())
                                == Some(JVAL_USER)
                            && let Some(parts) = prev
                                .get_mut(JKEY_PARTS)
                                .and_then(|v: &mut Value| v.as_array_mut())
                        {
                            parts.extend(new_parts.iter().cloned());
                            true
                        } else {
                            false
                        };
                        if !merged {
                            contents.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_USER)),
                                (JKEY_PARTS, Value::Array(new_parts)),
                            ]));
                        }
                    }
                    LlmMessageRole::Assistant => {
                        let mut parts: Vec<Value> = Vec::new();
                        if !m.get_content().is_empty() {
                            parts.push(json_obj(vec![(JKEY_TEXT, jstr(m.get_content()))]));
                        }
                        for tc in m.get_tool_calls().iter() {
                            let args_val: Value = from_str::<Value>(tc.get_arguments_json())
                                .unwrap_or_else(|_| Value::Object(Map::new()));
                            let mut part_entries: Vec<(&str, Value)> = vec![(
                                JKEY_FUNCTION_CALL,
                                json_obj(vec![
                                    (JKEY_NAME, jstr(tc.get_name())),
                                    (JKEY_ARGS, args_val),
                                ]),
                            )];
                            if !tc.get_thought_signature().is_empty() {
                                part_entries.push((
                                    JKEY_THOUGHT_SIGNATURE,
                                    jstr(tc.get_thought_signature()),
                                ));
                            }
                            parts.push(json_obj(part_entries));
                        }
                        if !parts.is_empty() {
                            contents.push(json_obj(vec![
                                (JKEY_ROLE, jstr(JVAL_MODEL)),
                                (JKEY_PARTS, Value::Array(parts)),
                            ]));
                        }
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
            let mut body_entries: Vec<(&str, Value)> =
                vec![(JKEY_CONTENTS, Value::Array(contents))];
            if !fn_decls.is_empty() {
                let tool_wrapper: Value =
                    json_obj(vec![(JKEY_FUNCTION_DECLARATIONS, Value::Array(fn_decls))]);
                body_entries.push((JKEY_TOOLS, Value::Array(vec![tool_wrapper])));
            }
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
    profile.apply_request_params(&mut payload);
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
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_normalized_trace_spans(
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

/// Parses an HTTP or HTTPS URL into host, port, `Host` header, and request path+query components.
///
/// # Arguments
///
/// - `&str` - Absolute `http://` or `https://` endpoint URL.
///
/// # Returns
///
/// - `Result<ParsedStreamUrl, String>` - Parsed endpoint components or validation error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parse_stream_http_url(url: &str) -> Result<ParsedStreamUrl, String> {
    let trimmed: &str = url.trim();
    let (is_https, rest): (bool, &str) =
        if let Some(after) = trimmed.strip_prefix(STREAM_URL_PREFIX_HTTPS) {
            (true, after)
        } else if let Some(after) = trimmed.strip_prefix(STREAM_URL_PREFIX_HTTP) {
            (false, after)
        } else {
            return Err(format!("unsupported streaming URL scheme: `{trimmed}`"));
        };
    let (authority, path_and_query): (&str, String) = if let Some(slash_idx) = rest.find(['/', '?'])
    {
        let auth: &str = &rest[..slash_idx];
        let tail: &str = &rest[slash_idx..];
        let normalized_tail: String = if tail.starts_with('?') {
            format!("/{tail}")
        } else {
            tail.to_string()
        };
        (auth, normalized_tail)
    } else {
        (rest, STREAM_DEFAULT_PATH.to_string())
    };
    if authority.is_empty() {
        return Err(format!("missing host in streaming URL `{trimmed}`"));
    }
    let default_port: u16 = if is_https { 443 } else { 80 };
    let (host, port, is_ipv6): (String, u16, bool) =
        if let Some(after_open) = authority.strip_prefix('[') {
            let close_idx: usize = after_open
                .find(']')
                .ok_or_else(|| format!("unterminated IPv6 host in `{trimmed}`"))?;
            let host_part: String = after_open[..close_idx].to_string();
            let after_close: &str = &after_open[close_idx + 1..];
            let port_num: u16 = if let Some(port_str) = after_close.strip_prefix(':') {
                port_str
                    .parse::<u16>()
                    .map_err(|_| format!("invalid port `{port_str}` in `{trimmed}`"))?
            } else {
                default_port
            };
            (host_part, port_num, true)
        } else if let Some((host_part, port_str)) = authority.rsplit_once(':') {
            let port_num: u16 = port_str
                .parse::<u16>()
                .map_err(|_| format!("invalid port `{port_str}` in `{trimmed}`"))?;
            (host_part.to_string(), port_num, false)
        } else {
            (authority.to_string(), default_port, false)
        };
    if host.is_empty() {
        return Err(format!("empty host in streaming URL `{trimmed}`"));
    }
    let host_header: String = if port == default_port {
        if is_ipv6 {
            format!("[{host}]")
        } else {
            host.clone()
        }
    } else if is_ipv6 {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    Ok(ParsedStreamUrl {
        is_https,
        host,
        port,
        host_header,
        path_and_query,
    })
}

/// Returns `true` when any outbound HTTP/HTTPS proxy environment variable is non-empty.
///
/// # Returns
///
/// - `bool` - `true` when requests should use the buffered proxy-aware client path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn has_http_proxy_env() -> bool {
    HTTP_PROXY_ENV_KEYS.iter().any(|key: &&str| {
        env::var(key)
            .ok()
            .is_some_and(|val: String| !val.trim().is_empty())
    })
}

/// Returns `true` when `host` matches an entry in `NO_PROXY` / `no_proxy`.
///
/// # Arguments
///
/// - `&str` - Target hostname to check against proxy bypass rules.
///
/// # Returns
///
/// - `bool` - `true` when outbound requests to `host` should connect directly.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn host_matches_no_proxy(host: &str) -> bool {
    let host_lower: String = host.trim().to_ascii_lowercase();
    if host_lower.is_empty() {
        return false;
    }
    for key in NO_PROXY_ENV_KEYS.iter() {
        let Ok(raw) = env::var(key) else {
            continue;
        };
        for entry in raw.split(',') {
            let token: &str = entry.trim();
            if token.is_empty() {
                continue;
            }
            if token == "*" {
                return true;
            }
            let rule_host: String = token
                .split(':')
                .next()
                .unwrap_or(token)
                .trim_start_matches('.')
                .to_ascii_lowercase();
            if rule_host.is_empty() {
                continue;
            }
            if host_lower == rule_host || host_lower.ends_with(&format!(".{rule_host}")) {
                return true;
            }
        }
    }
    false
}

/// Resolves the configured outbound proxy URL for `parsed` while honoring `NO_PROXY` / `no_proxy`.
///
/// # Arguments
///
/// - `&ParsedStreamUrl` - Target HTTP or HTTPS endpoint.
///
/// # Returns
///
/// - `Option<String>` - Trimmed proxy URL when proxy routing applies, or `None` for direct connection.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_http_proxy_url_for_target(parsed: &ParsedStreamUrl) -> Option<String> {
    if host_matches_no_proxy(&parsed.host) {
        return None;
    }
    let keys: &[&str; 4] = if parsed.is_https {
        &HTTPS_TARGET_PROXY_ENV_KEYS
    } else {
        &HTTP_TARGET_PROXY_ENV_KEYS
    };
    for key in keys.iter() {
        if let Ok(raw) = env::var(key) {
            let trimmed: &str = raw.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// Opens a connected plain `TcpStream` to `(host, port)` with bounded connect, read, and write timeouts.
///
/// # Arguments
///
/// - `&str` - Remote hostname or IP literal.
/// - `u16` - Remote TCP port.
/// - `Duration` - TCP connect timeout.
///
/// # Returns
///
/// - `Result<TcpStream, String>` - Configured TCP stream or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
fn connect_live_tcp_socket(
    host: &str,
    port: u16,
    connect_timeout: Duration,
) -> Result<TcpStream, String> {
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|err: io::Error| format!("DNS resolve failed for `{host}:{port}`: {err}"))?
        .collect();
    if addrs.is_empty() {
        return Err(format!("no socket addresses resolved for `{host}:{port}`"));
    }
    let mut last_err: String = String::new();
    let mut connected: Option<TcpStream> = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, connect_timeout) {
            Ok(stream) => {
                connected = Some(stream);
                break;
            }
            Err(err) => {
                last_err = format!("connect to `{addr}` failed: {err}");
            }
        }
    }
    let tcp: TcpStream = connected.ok_or(last_err)?;
    let _: io::Result<()> = tcp.set_nodelay(true);
    let _: io::Result<()> =
        tcp.set_read_timeout(Some(Duration::from_millis(LIVE_STREAM_READ_POLL_MS)));
    let _: io::Result<()> =
        tcp.set_write_timeout(Some(Duration::from_millis(LIVE_STREAM_WRITE_POLL_MS)));
    Ok(tcp)
}

/// Wraps an established `TcpStream` in a `rustls` TLS client stream targeting `host`.
///
/// # Arguments
///
/// - `TcpStream` - Connected plain TCP socket or HTTP `CONNECT` tunnel socket.
/// - `&str` - Target TLS SNI hostname.
///
/// # Returns
///
/// - `Result<LiveHttpStream, String>` - TLS-wrapped live stream or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
fn wrap_tcp_in_tls_stream(tcp: TcpStream, host: &str) -> Result<LiveHttpStream, String> {
    let server_name: ServerName<'static> = match ServerName::try_from(host.to_string()) {
        Ok(name) => name,
        Err(err) => return Err(format!("invalid TLS server name `{host}`: {err}")),
    };
    let tls_cfg: Arc<ClientConfig> =
        shared_http1_tls_config().map_err(|err: http_request::Error| {
            format!("TLS handshake initialization failed: {err}")
        })?;
    let tls_conn: ClientConnection = match ClientConnection::new(tls_cfg, server_name) {
        Ok(conn) => conn,
        Err(err) => return Err(format!("TLS handshake initialization failed: {err}")),
    };
    Ok(LiveHttpStream::Tls(Box::new(StreamOwned::new(
        tls_conn, tcp,
    ))))
}

/// Connects a plain TCP or rustls TLS stream to `parsed` with bounded connect/read/write timeouts.
///
/// # Arguments
///
/// - `&ParsedStreamUrl` - Parsed endpoint target.
/// - `Duration` - TCP connection timeout.
///
/// # Returns
///
/// - `Result<LiveHttpStream, String>` - Connected bidirectional stream ready for HTTP/1.1 I/O.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn connect_live_http_stream(
    parsed: &ParsedStreamUrl,
    connect_timeout: Duration,
) -> Result<LiveHttpStream, String> {
    let tcp: TcpStream = connect_live_tcp_socket(&parsed.host, parsed.port, connect_timeout)?;
    if !parsed.is_https {
        return Ok(LiveHttpStream::Plain(tcp));
    }
    wrap_tcp_in_tls_stream(tcp, &parsed.host)
}

/// Connects a live streaming HTTP/HTTPS transport through an unauthenticated `http://` proxy, establishing an HTTP `CONNECT` tunnel for HTTPS targets.
///
/// # Arguments
///
/// - `&ParsedStreamUrl` - Target origin endpoint.
/// - `&ParsedStreamUrl` - Parsed `http://` proxy endpoint.
/// - `Duration` - Connect and tunnel-handshake timeout.
/// - `&AtomicBool` - Cooperative cancellation flag polled during tunnel establishment.
///
/// # Returns
///
/// - `Result<LiveHttpStream, String>` - Tunneled TLS stream (for HTTPS) or plain proxy TCP stream (for HTTP).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn connect_live_http_stream_via_http_proxy(
    parsed: &ParsedStreamUrl,
    proxy: &ParsedStreamUrl,
    connect_timeout: Duration,
    cancel_flag: &AtomicBool,
) -> Result<LiveHttpStream, String> {
    let mut tcp: TcpStream = connect_live_tcp_socket(&proxy.host, proxy.port, connect_timeout)?;
    if !parsed.is_https {
        return Ok(LiveHttpStream::Plain(tcp));
    }
    let authority: String = if parsed.host.contains(':') {
        format!("[{}]:{}", parsed.host, parsed.port)
    } else {
        format!("{}:{}", parsed.host, parsed.port)
    };
    let connect_req: String = format!(
        "CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\nProxy-Connection: Keep-Alive\r\n\r\n"
    );
    write_all_with_cancel(
        &mut tcp,
        connect_req.as_bytes(),
        cancel_flag,
        connect_timeout,
    )
    .map_err(|err: io::Error| format!("write HTTP proxy CONNECT failed: {err}"))?;
    flush_with_cancel(&mut tcp, cancel_flag, connect_timeout)
        .map_err(|err: io::Error| format!("flush HTTP proxy CONNECT failed: {err}"))?;
    let mut head_buf: Vec<u8> = Vec::with_capacity(256);
    let mut one_byte: [u8; 1] = [0u8; 1];
    let started: Instant = Instant::now();
    loop {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(HTTP_ERR_CANCELLED.to_string());
        }
        match tcp.read(&mut one_byte) {
            Ok(0) => return Err("HTTP proxy closed connection during CONNECT".to_string()),
            Ok(_) => {
                head_buf.push(one_byte[0]);
                if head_buf.ends_with(b"\r\n\r\n") {
                    break;
                }
                if head_buf.len() >= PROXY_CONNECT_MAX_HEAD_BYTES {
                    return Err("HTTP proxy CONNECT response header too large".to_string());
                }
            }
            Err(err)
                if matches!(
                    err.kind(),
                    ErrorKind::Interrupted | ErrorKind::WouldBlock | ErrorKind::TimedOut
                ) =>
            {
                if started.elapsed() >= connect_timeout {
                    return Err("HTTP proxy CONNECT timed out".to_string());
                }
            }
            Err(err) => return Err(format!("read HTTP proxy CONNECT response failed: {err}")),
        }
    }
    let head_str: Cow<'_, str> = String::from_utf8_lossy(&head_buf);
    let status_line: &str = head_str.lines().next().unwrap_or("");
    let status_code: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|tok: &str| tok.parse::<u16>().ok())
        .unwrap_or(0);
    if !(200..300).contains(&status_code) {
        return Err(format!(
            "HTTP proxy CONNECT to `{authority}` failed with status {status_code}"
        ));
    }
    wrap_tcp_in_tls_stream(tcp, &parsed.host)
}

/// Writes `payload` completely to `writer` in bounded chunks while retrying `Interrupted`, `WouldBlock`, and `TimedOut` up to `idle_timeout` and polling `cancel_flag`.
///
/// # Arguments
///
/// - `&mut W` - Target writable transport (plain TCP or `rustls::StreamOwned`).
/// - `&[u8]` - Complete request bytes to transmit.
/// - `&AtomicBool` - Cooperative cancellation flag checked between chunks and transient retries.
/// - `Duration` - Maximum stall duration allowed without forward write progress.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` once all bytes are accepted by `writer`, or a cancellation, timeout, or fatal I/O error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_all_with_cancel<W>(
    writer: &mut W,
    payload: &[u8],
    cancel_flag: &AtomicBool,
    idle_timeout: Duration,
) -> io::Result<()>
where
    W: Write,
{
    let effective_timeout: Duration = if idle_timeout.is_zero() {
        Duration::from_millis(1)
    } else {
        idle_timeout
    };
    let mut written: usize = 0;
    let mut last_progress: Instant = Instant::now();
    while written < payload.len() {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(io::Error::new(ErrorKind::Interrupted, STREAM_ERR_CANCELLED));
        }
        let end: usize = written
            .saturating_add(LIVE_STREAM_WRITE_CHUNK_BYTES)
            .min(payload.len());
        let attempt_started: Instant = Instant::now();
        match writer.write(&payload[written..end]) {
            Ok(0) => {
                return Err(io::Error::new(ErrorKind::WriteZero, STREAM_ERR_WRITE_ZERO));
            }
            Ok(n) => {
                written = written.saturating_add(n);
                last_progress = Instant::now();
            }
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(err)
                if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut =>
            {
                if cancel_flag.load(Ordering::Acquire) {
                    return Err(io::Error::new(ErrorKind::Interrupted, STREAM_ERR_CANCELLED));
                }
                if last_progress.elapsed() >= effective_timeout {
                    return Err(io::Error::new(
                        ErrorKind::TimedOut,
                        STREAM_ERR_WRITE_TIMEOUT,
                    ));
                }
                if attempt_started.elapsed() < Duration::from_millis(1) {
                    let remaining: Duration =
                        effective_timeout.saturating_sub(last_progress.elapsed());
                    let pause: Duration =
                        remaining.min(Duration::from_millis(LIVE_STREAM_WOULDBLOCK_SLEEP_MS));
                    if !pause.is_zero() {
                        sleep(pause);
                    }
                }
            }
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

/// Flushes buffered bytes on `writer` while retrying `Interrupted`, `WouldBlock`, and `TimedOut` up to `idle_timeout` and polling `cancel_flag`.
///
/// # Arguments
///
/// - `&mut W` - Target writable transport to drain.
/// - `&AtomicBool` - Cooperative cancellation flag checked before and between transient retries.
/// - `Duration` - Maximum flush stall duration before returning `TimedOut`.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` when flushed completely, or a cancellation, timeout, or fatal I/O error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn flush_with_cancel<W>(
    writer: &mut W,
    cancel_flag: &AtomicBool,
    idle_timeout: Duration,
) -> io::Result<()>
where
    W: Write,
{
    let effective_timeout: Duration = if idle_timeout.is_zero() {
        Duration::from_millis(1)
    } else {
        idle_timeout
    };
    let flush_started: Instant = Instant::now();
    loop {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(io::Error::new(ErrorKind::Interrupted, STREAM_ERR_CANCELLED));
        }
        let attempt_started: Instant = Instant::now();
        match writer.flush() {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(err)
                if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut =>
            {
                if cancel_flag.load(Ordering::Acquire) {
                    return Err(io::Error::new(ErrorKind::Interrupted, STREAM_ERR_CANCELLED));
                }
                if flush_started.elapsed() >= effective_timeout {
                    return Err(io::Error::new(
                        ErrorKind::TimedOut,
                        STREAM_ERR_WRITE_TIMEOUT,
                    ));
                }
                if attempt_started.elapsed() < Duration::from_millis(1) {
                    let remaining: Duration =
                        effective_timeout.saturating_sub(flush_started.elapsed());
                    let pause: Duration =
                        remaining.min(Duration::from_millis(LIVE_STREAM_WOULDBLOCK_SLEEP_MS));
                    if !pause.is_zero() {
                        sleep(pause);
                    }
                }
            }
            Err(err) => return Err(err),
        }
    }
}

/// Reads an HTTP/1.1 response status code and lowercase header map, skipping intermediate `1xx` responses.
///
/// # Arguments
///
/// - `&mut R` - Buffered response stream positioned at the HTTP status line.
///
/// # Returns
///
/// - `Result<(u16, HashMap<String, String>), String>` - Parsed HTTP status code and lowercase header map.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_http_response_head<R>(
    reader: &mut R,
) -> Result<(u16, HashMap<String, String>), String>
where
    R: BufRead,
{
    let mut total_bytes: usize = 0;
    loop {
        let mut status_line: Vec<u8> = Vec::new();
        let n: usize = reader
            .read_until(b'\n', &mut status_line)
            .map_err(|err: io::Error| format!("read HTTP status line failed: {err}"))?;
        if n == 0 {
            return Err(STREAM_ERR_CLOSED_BEFORE_STATUS.to_string());
        }
        total_bytes = total_bytes.saturating_add(n);
        if total_bytes > LIVE_STREAM_MAX_HEADER_BYTES {
            return Err(STREAM_ERR_HEADERS_TOO_LARGE.to_string());
        }
        let status_str: &str = from_utf8(&status_line)
            .map_err(|err: Utf8Error| format!("invalid UTF-8 status line: {err}"))?
            .trim();
        let status_code: u16 = status_str
            .split_whitespace()
            .nth(1)
            .and_then(|tok: &str| tok.parse::<u16>().ok())
            .ok_or_else(|| format!("malformed HTTP status line: `{status_str}`"))?;
        let mut headers: HashMap<String, String> = HashMap::new();
        loop {
            let mut hline: Vec<u8> = Vec::new();
            let hn: usize = reader
                .read_until(b'\n', &mut hline)
                .map_err(|err: io::Error| format!("read HTTP header failed: {err}"))?;
            if hn == 0 {
                break;
            }
            total_bytes = total_bytes.saturating_add(hn);
            if total_bytes > LIVE_STREAM_MAX_HEADER_BYTES {
                return Err(STREAM_ERR_HEADERS_TOO_LARGE.to_string());
            }
            if hline == b"\r\n" || hline == b"\n" {
                break;
            }
            let header_cow: Cow<'_, str> = String::from_utf8_lossy(&hline);
            if let Some((k, v)) = header_cow.split_once(':') {
                let key_lc: String = k.trim().to_ascii_lowercase();
                let val_trim: String = v.trim().to_string();
                let _: Option<String> = headers.insert(key_lc, val_trim);
            }
        }
        if (100..200).contains(&status_code) {
            continue;
        }
        return Ok((status_code, headers));
    }
}

/// Resolves an HTTP redirect `Location` header relative to `current`.
///
/// # Arguments
///
/// - `&ParsedStreamUrl` - Current request endpoint.
/// - `&str` - Raw `Location` header value.
///
/// # Returns
///
/// - `String` - Normalized absolute redirect URL.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn resolve_stream_redirect_url(current: &ParsedStreamUrl, location: &str) -> String {
    let trimmed: &str = location.trim();
    if trimmed.starts_with(STREAM_URL_PREFIX_HTTP) || trimmed.starts_with(STREAM_URL_PREFIX_HTTPS) {
        return trimmed.to_string();
    }
    let scheme: &str = if current.is_https {
        STREAM_SCHEME_HTTPS
    } else {
        STREAM_SCHEME_HTTP
    };
    if trimmed.starts_with('/') {
        format!("{scheme}://{}{trimmed}", current.host_header)
    } else {
        format!("{scheme}://{}/{trimmed}", current.host_header)
    }
}

/// Dispatches one HTTP/1.1 streaming POST request directly over TCP/TLS so every SSE token invokes `on_chunk` live without waiting for EOF.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Active provider profile.
/// - `&str` - Resolved API key secret.
/// - `&str` - Target endpoint URL.
/// - `&[u8]` - Serialized JSON request payload.
/// - `&AtomicBool` - Cooperative cancellation flag.
/// - `&mut ChunkFn` - Live callback invoked with `(is_reasoning, text_slice)`.
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Finalized provider step response or structured error.
#[cfg(not(target_arch = "wasm32"))]
fn call_provider_live_http_stream_once<ChunkFn>(
    profile: &ModelProviderProfile,
    resolved_key: &str,
    initial_url: &str,
    req_bytes: &[u8],
    cancel_flag: &AtomicBool,
    on_chunk: &mut ChunkFn,
) -> Result<ProviderStepResponse, String>
where
    ChunkFn: FnMut(bool, &str),
{
    let timeout_secs: u64 = LLM_HTTP_TIMEOUT_SECS.max(10);
    let idle_timeout: Duration = Duration::from_secs(timeout_secs);
    let connect_timeout: Duration =
        Duration::from_millis(LLM_CONNECT_TIMEOUT_MS.min(timeout_secs.saturating_mul(1000)));
    let mut current_url: String = initial_url.to_string();
    for redirect_idx in 0..=LLM_MAX_REDIRECTS {
        if cancel_flag.load(Ordering::Acquire) {
            return Err(STREAM_ERR_CANCELLED.to_string());
        }
        let parsed: ParsedStreamUrl = parse_stream_http_url(&current_url)?;
        let mut stream: LiveHttpStream = connect_live_http_stream(&parsed, connect_timeout)?;
        let mut req_head: Vec<u8> = Vec::with_capacity(512 + req_bytes.len());
        let _: io::Result<()> = write!(
            &mut req_head,
            "POST {} HTTP/1.1\r\nHost: {}\r\nAccept: {MIME_EVENT_STREAM}, application/json\r\nAccept-Encoding: identity\r\nConnection: close\r\nContent-Length: {}\r\n",
            parsed.path_and_query,
            parsed.host_header,
            req_bytes.len()
        );
        for (hk, hv) in build_provider_request_headers(profile, resolved_key, true) {
            let hk_lc: String = hk.to_ascii_lowercase();
            if hk_lc == STREAM_HDR_HOST
                || hk_lc == STREAM_HDR_CONTENT_LENGTH
                || hk_lc == STREAM_HDR_CONNECTION
                || hk_lc == STREAM_HDR_ACCEPT_ENCODING
            {
                continue;
            }
            let _: io::Result<()> = write!(&mut req_head, "{hk}: {hv}\r\n");
        }
        req_head.extend_from_slice(b"\r\n");
        req_head.extend_from_slice(req_bytes);
        let write_timeout: Duration =
            connect_timeout.max(Duration::from_secs(LIVE_STREAM_WRITE_TIMEOUT_SECS));
        write_all_with_cancel(&mut stream, &req_head, cancel_flag, write_timeout).map_err(
            |err: io::Error| {
                if cancel_flag.load(Ordering::Acquire) {
                    STREAM_ERR_CANCELLED.to_string()
                } else {
                    format!("write LLM request failed: {err}")
                }
            },
        )?;
        flush_with_cancel(&mut stream, cancel_flag, write_timeout).map_err(|err: io::Error| {
            if cancel_flag.load(Ordering::Acquire) {
                STREAM_ERR_CANCELLED.to_string()
            } else {
                format!("flush LLM request failed: {err}")
            }
        })?;
        let cancel_reader: CancelAwareStreamReader<'_, LiveHttpStream> = CancelAwareStreamReader {
            inner: stream,
            cancel_flag,
            idle_timeout,
        };
        let mut buf_reader: BufReader<CancelAwareStreamReader<'_, LiveHttpStream>> =
            BufReader::new(cancel_reader);
        let (status_code, headers): (u16, HashMap<String, String>) =
            read_http_response_head(&mut buf_reader)?;
        let is_redirect: bool =
            status_code == 301 || status_code == 302 || status_code == 307 || status_code == 308;
        if is_redirect
            && redirect_idx < LLM_MAX_REDIRECTS
            && let Some(loc) = headers.get(STREAM_HDR_LOCATION)
        {
            current_url = resolve_stream_redirect_url(&parsed, loc);
            continue;
        }
        let is_chunked: bool = headers
            .get(STREAM_HDR_TRANSFER_ENCODING)
            .is_some_and(|v: &String| v.to_ascii_lowercase().contains(STREAM_TRANSFER_CHUNKED));
        let content_len: Option<u64> = headers
            .get(STREAM_HDR_CONTENT_LENGTH)
            .and_then(|v: &String| v.trim().parse::<u64>().ok());
        let content_type: String = headers
            .get(STREAM_HDR_CONTENT_TYPE)
            .map(|v: &String| v.to_ascii_lowercase())
            .unwrap_or_default();
        if status_code >= 400 {
            let mut err_buf: Vec<u8> = Vec::new();
            if is_chunked {
                let mut chunked: HttpChunkedReader<
                    BufReader<CancelAwareStreamReader<'_, LiveHttpStream>>,
                > = HttpChunkedReader::new(buf_reader);
                let _: io::Result<usize> = (&mut chunked)
                    .take(LIVE_STREAM_ERR_BODY_LIMIT as u64)
                    .read_to_end(&mut err_buf);
            } else {
                let limit: u64 = content_len
                    .unwrap_or(LIVE_STREAM_ERR_BODY_LIMIT as u64)
                    .min(LIVE_STREAM_ERR_BODY_LIMIT as u64);
                let _: io::Result<usize> = (&mut buf_reader).take(limit).read_to_end(&mut err_buf);
            }
            let err_text: String = String::from_utf8_lossy(&err_buf).into_owned();
            return Err(format_http_status_error(
                &current_url,
                status_code,
                &err_text,
            ));
        }
        let stream_capable_ct: bool = content_type.contains(MIME_EVENT_STREAM)
            || content_type.contains("text/plain")
            || (content_type.is_empty() && is_chunked);
        if stream_capable_ct {
            if is_chunked {
                let chunked: HttpChunkedReader<
                    BufReader<CancelAwareStreamReader<'_, LiveHttpStream>>,
                > = HttpChunkedReader::new(buf_reader);
                return read_provider_sse_stream_dispatch(
                    profile.get_wire_api(),
                    BufReader::new(chunked),
                    cancel_flag,
                    on_chunk,
                );
            }
            if let Some(len) = content_len {
                return read_provider_sse_stream_dispatch(
                    profile.get_wire_api(),
                    BufReader::new(buf_reader.take(len)),
                    cancel_flag,
                    on_chunk,
                );
            }
            return read_provider_sse_stream_dispatch(
                profile.get_wire_api(),
                buf_reader,
                cancel_flag,
                on_chunk,
            );
        }
        let mut raw_body: Vec<u8> = Vec::new();
        if is_chunked {
            let mut chunked: HttpChunkedReader<
                BufReader<CancelAwareStreamReader<'_, LiveHttpStream>>,
            > = HttpChunkedReader::new(buf_reader);
            chunked
                .read_to_end(&mut raw_body)
                .map_err(|err: io::Error| format!("read chunked response failed: {err}"))?;
        } else if let Some(len) = content_len {
            buf_reader
                .take(len)
                .read_to_end(&mut raw_body)
                .map_err(|err: io::Error| format!("read response body failed: {err}"))?;
        } else {
            buf_reader
                .read_to_end(&mut raw_body)
                .map_err(|err: io::Error| format!("read response body failed: {err}"))?;
        }
        if raw_body.is_empty() {
            return Err(format!("{HTTP_ERR_EMPTY_BODY} from `{current_url}`"));
        }
        let text_body: String = String::from_utf8_lossy(&raw_body).into_owned();
        let trimmed_body: &str = text_body.trim_start();
        if trimmed_body.is_empty() {
            return Err(format!("{HTTP_ERR_EMPTY_BODY} from `{current_url}`"));
        }
        if trimmed_body.starts_with(SSE_DATA_PREFIX) || trimmed_body.starts_with(SSE_EVENT_PREFIX) {
            let cursor: io::Cursor<&[u8]> = io::Cursor::new(raw_body.as_slice());
            return read_provider_sse_stream_dispatch(
                profile.get_wire_api(),
                cursor,
                cancel_flag,
                on_chunk,
            );
        }
        let parsed_json: Value = from_str::<Value>(&text_body)
            .map_err(|err: Error| format!("invalid JSON response from `{current_url}`: {err}"))?;
        let result: ProviderStepResponse =
            parse_provider_response_detailed(profile.get_wire_api(), &parsed_json);
        if !result.get_reasoning_text().is_empty() {
            on_chunk(true, result.get_reasoning_text().as_str());
        }
        if !result.get_text().is_empty() {
            on_chunk(false, result.get_text().as_str());
        }
        return Ok(result);
    }
    Err(format!("too many HTTP redirects from `{initial_url}`"))
}

/// Body of the `call_provider_once_streaming_dispatch` free function.
///
/// # Arguments
///
/// - `&HttpClient` - Shared reference to a `HttpClient`.
/// - `&ModelProviderProfile` - Shared reference to a `ModelProviderProfile`.
/// - `&str` - Shared reference to a `str`.
/// - `&[LlmChatMessage]` - Shared reference to a `[LlmChatMessage]`.
/// - `&[Value]` - Shared reference to a `[Value]`.
/// - `(bool, &AtomicBool)` - A `(bool, &AtomicBool)` parameter.
/// - `&mut ChunkFn` - Mutable reference to a `ChunkFn` (mutated in place).
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Result of the operation; an `Err` variant on failure.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn call_provider_once_streaming_dispatch<ChunkFn>(
    client: &HttpClient,
    profile: &ModelProviderProfile,
    resolved_key: &str,
    messages: &[LlmChatMessage],
    tools: &[Value],
    stream_ctrl: (bool, &AtomicBool),
    on_chunk: &mut ChunkFn,
) -> Result<ProviderStepResponse, String>
where
    ChunkFn: FnMut(bool, &str),
{
    call_provider_once_streaming_dispatch_with_epoch(
        client,
        profile,
        resolved_key,
        messages,
        tools,
        (stream_ctrl.0, stream_ctrl.1, None, None),
        on_chunk,
    )
}

/// Returns the shared process-wide registry of `(base_url, wire_api)` endpoints that rejected `prompt_cache_key`.
///
/// # Returns
///
/// - `&'static RwLock<HashSet<String>>` - Shared lock guarding unsupported endpoint identifiers.
fn unsupported_prompt_cache_key_endpoints() -> &'static RwLock<HashSet<String>> {
    UNSUPPORTED_PROMPT_CACHE_KEY_ENDPOINTS.get_or_init(|| RwLock::new(HashSet::new()))
}

/// Builds the normalized `(base_url, wire_api)` identifier keying in-process `prompt_cache_key` fallback decisions.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile.
///
/// # Returns
///
/// - `String` - Normalized lowercase endpoint and wire-API key.
fn prompt_cache_key_endpoint_id(profile: &ModelProviderProfile) -> String {
    format!(
        "{}|{}",
        profile.normalized_base_url().to_ascii_lowercase(),
        profile.get_wire_api().display_label()
    )
}

/// Returns `true` when `endpoint_id` previously rejected `prompt_cache_key` in this process.
///
/// # Arguments
///
/// - `&str` - Normalized endpoint identifier from `prompt_cache_key_endpoint_id`.
///
/// # Returns
///
/// - `bool` - `true` when `prompt_cache_key` should be omitted proactively.
fn endpoint_rejects_prompt_cache_key(endpoint_id: &str) -> bool {
    let guard: RwLockReadGuard<'_, HashSet<String>> =
        safe_rwlock_read(unsupported_prompt_cache_key_endpoints());
    guard.contains(endpoint_id)
}

/// Records `endpoint_id` as rejecting `prompt_cache_key` so subsequent requests omit it without a wasted round-trip.
///
/// # Arguments
///
/// - `&str` - Normalized endpoint identifier from `prompt_cache_key_endpoint_id`.
fn mark_endpoint_rejects_prompt_cache_key(endpoint_id: &str) {
    let mut guard: RwLockWriteGuard<'_, HashSet<String>> =
        safe_rwlock_write(unsupported_prompt_cache_key_endpoints());
    let _: bool = guard.insert(endpoint_id.to_string());
}

/// Returns `true` when `lower_err` represents an HTTP 400 or HTTP 422 upstream client rejection.
///
/// # Arguments
///
/// - `&str` - Lowercased upstream provider error string.
///
/// # Returns
///
/// - `bool` - `true` when status 400 or 422 is present.
fn is_http_400_or_422_lower(lower_err: &str) -> bool {
    lower_err.contains(HTTP_STATUS_400_MARKER) || lower_err.contains(HTTP_STATUS_422_MARKER)
}

/// Returns `true` when `err` represents an HTTP 400 or 422 response rejecting `prompt_cache_key` as an unsupported field.
///
/// # Arguments
///
/// - `&str` - Formatted upstream provider error string.
///
/// # Returns
///
/// - `bool` - `true` when retrying once without `prompt_cache_key` is safe.
pub(crate) fn is_prompt_cache_key_rejected_error(err: &str) -> bool {
    let lower: String = err.to_ascii_lowercase();
    is_http_400_or_422_lower(&lower)
        && lower.contains(JKEY_PROMPT_CACHE_KEY)
        && PROMPT_CACHE_KEY_REJECT_MARKERS
            .iter()
            .any(|marker: &&str| lower.contains(*marker))
}

/// Returns the shared process-wide registry of `(base_url, wire_api, model_id)` keys requiring `max_tokens` parameter rewriting.
///
/// # Returns
///
/// - `&'static RwLock<HashMap<String, &'static str>>` - Shared lock guarding cached replacement parameter names.
fn max_tokens_rewrite_endpoints() -> &'static RwLock<HashMap<String, &'static str>> {
    MAX_TOKENS_REWRITE_ENDPOINTS.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Builds the normalized `(base_url, wire_api, model_id)` identifier keying in-process `max_tokens` rewrite decisions.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile.
///
/// # Returns
///
/// - `String` - Normalized lowercase endpoint, wire-API, and model identifier key.
fn max_tokens_compat_key(profile: &ModelProviderProfile) -> String {
    format!(
        "{}|{}|{}",
        profile.normalized_base_url().to_ascii_lowercase(),
        profile.get_wire_api().display_label(),
        profile.get_model_id().trim().to_ascii_lowercase()
    )
}

/// Looks up any cached `max_tokens` replacement key (`max_completion_tokens` or `max_output_tokens`) for `compat_key`.
///
/// # Arguments
///
/// - `&str` - Normalized endpoint and model identifier from `max_tokens_compat_key`.
///
/// # Returns
///
/// - `Option<&'static str>` - Replacement JSON parameter key when cached.
fn cached_max_tokens_replacement(compat_key: &str) -> Option<&'static str> {
    let guard: RwLockReadGuard<'_, HashMap<String, &'static str>> =
        safe_rwlock_read(max_tokens_rewrite_endpoints());
    guard.get(compat_key).copied()
}

/// Records `replacement` as the required `max_tokens` replacement parameter for `compat_key`.
///
/// # Arguments
///
/// - `&str` - Normalized endpoint and model identifier from `max_tokens_compat_key`.
/// - `&'static str` - Replacement JSON parameter key (`max_completion_tokens` or `max_output_tokens`).
fn record_max_tokens_replacement(compat_key: &str, replacement: &'static str) {
    let mut guard: RwLockWriteGuard<'_, HashMap<String, &'static str>> =
        safe_rwlock_write(max_tokens_rewrite_endpoints());
    let _: Option<&'static str> = guard.insert(compat_key.to_string(), replacement);
}

/// Detects an upstream HTTP 400 or 422 rejection of `max_tokens` that specifies `max_completion_tokens` or `max_output_tokens` instead.
///
/// # Arguments
///
/// - `&str` - Formatted upstream provider error string.
///
/// # Returns
///
/// - `Option<&'static str>` - Replacement JSON key name when rewriting and retrying once is safe.
pub(crate) fn detect_max_tokens_replacement_key(err: &str) -> Option<&'static str> {
    let lower: String = err.to_ascii_lowercase();
    if !is_http_400_or_422_lower(&lower) || !lower.contains(JKEY_MAX_TOKENS) {
        return None;
    }
    let rejected: bool = PROMPT_CACHE_KEY_REJECT_MARKERS
        .iter()
        .any(|marker: &&str| lower.contains(*marker));
    if !rejected {
        return None;
    }
    if lower.contains(JKEY_MAX_COMPLETION_TOKENS) {
        Some(JKEY_MAX_COMPLETION_TOKENS)
    } else if lower.contains(JKEY_MAX_OUTPUT_TOKENS) {
        Some(JKEY_MAX_OUTPUT_TOKENS)
    } else {
        None
    }
}

/// Rewrites `max_tokens` in `obj` to `target_key` (or removes `max_tokens` when `target_key` is already set).
///
/// # Arguments
///
/// - `&mut Map<String, Value>` - Mutable JSON payload object.
/// - `&str` - Replacement parameter name (`max_completion_tokens` or `max_output_tokens`).
///
/// # Returns
///
/// - `bool` - `true` when `max_tokens` was present and mutated.
fn rewrite_max_tokens_param(obj: &mut Map<String, Value>, target_key: &str) -> bool {
    let Some(val) = obj.remove(JKEY_MAX_TOKENS) else {
        return false;
    };
    if !obj.contains_key(target_key) {
        let _: Option<Value> = obj.insert(target_key.to_string(), val);
    }
    true
}

/// Applies cached endpoint compatibility overrides (`prompt_cache_key` omission and `max_tokens` rewriting) to an outgoing JSON request payload.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile.
/// - `&mut Value` - Mutable outgoing JSON payload object.
pub(crate) fn apply_cached_provider_param_compat(
    profile: &ModelProviderProfile,
    payload: &mut Value,
) {
    let Some(obj) = payload.as_object_mut() else {
        return;
    };
    if !profile
        .get_request_params()
        .contains_key(JKEY_PROMPT_CACHE_KEY)
    {
        let endpoint_id: String = prompt_cache_key_endpoint_id(profile);
        if endpoint_rejects_prompt_cache_key(&endpoint_id) {
            let _: Option<Value> = obj.remove(JKEY_PROMPT_CACHE_KEY);
        }
    }
    let compat_key: String = max_tokens_compat_key(profile);
    if let Some(target_key) = cached_max_tokens_replacement(&compat_key) {
        let _: bool = rewrite_max_tokens_param(obj, target_key);
    }
}

/// Mutates `payload` in place and caches endpoint compatibility when `err_msg` is an HTTP 400/422 rejection of an auto-injected `prompt_cache_key` or an unsupported `max_tokens` parameter.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target provider profile.
/// - `&mut Value` - Mutable outgoing JSON payload object to adjust for retry.
/// - `&str` - Formatted upstream HTTP error diagnostic.
///
/// # Returns
///
/// - `bool` - `true` when `payload` was updated and retrying once is safe.
pub(crate) fn try_mutate_payload_for_param_error(
    profile: &ModelProviderProfile,
    payload: &mut Value,
    err_msg: &str,
) -> bool {
    let Some(obj) = payload.as_object_mut() else {
        return false;
    };
    if !profile
        .get_request_params()
        .contains_key(JKEY_PROMPT_CACHE_KEY)
        && obj.contains_key(JKEY_PROMPT_CACHE_KEY)
        && is_prompt_cache_key_rejected_error(err_msg)
    {
        let _: Option<Value> = obj.remove(JKEY_PROMPT_CACHE_KEY);
        let endpoint_id: String = prompt_cache_key_endpoint_id(profile);
        mark_endpoint_rejects_prompt_cache_key(&endpoint_id);
        return true;
    }
    if obj.contains_key(JKEY_MAX_TOKENS)
        && let Some(target_key) = detect_max_tokens_replacement_key(err_msg)
    {
        let mutated: bool = rewrite_max_tokens_param(obj, target_key);
        if mutated {
            let compat_key: String = max_tokens_compat_key(profile);
            record_max_tokens_replacement(&compat_key, target_key);
            return true;
        }
    }
    false
}

/// Sends an already-encoded JSON payload to `url` over either the live HTTP/1.1 streaming transport or the buffered retryable HTTP client.
///
/// # Arguments
///
/// - `&HttpClient` - Reusable HTTP client handle.
/// - `&ModelProviderProfile` - Target custom model profile.
/// - `&str` - Resolved runtime API key string.
/// - `&str` - Target HTTP endpoint URL.
/// - `&[u8]` - Serialized JSON request payload bytes.
/// - `(bool, &AtomicBool)` - Tuple `(request_stream, cancel_flag)`.
/// - `&mut ChunkFn` - Unified live callback invoked with `(is_reasoning, slice)`.
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Decoded provider step response or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
fn send_encoded_provider_payload<ChunkFn>(
    client: &HttpClient,
    profile: &ModelProviderProfile,
    resolved_key: &str,
    url: &str,
    req_bytes: &[u8],
    stream_and_cancel: (bool, &AtomicBool),
    on_chunk: &mut ChunkFn,
) -> Result<ProviderStepResponse, String>
where
    ChunkFn: FnMut(bool, &str),
{
    let (request_stream, cancel_flag): (bool, &AtomicBool) = stream_and_cancel;
    if request_stream && !has_http_proxy_env() {
        return call_provider_live_http_stream_once(
            profile,
            resolved_key,
            url,
            req_bytes,
            cancel_flag,
            on_chunk,
        );
    }
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let resp: HttpResponse = send_http_with_retry(&policy, cancel_flag, url, || {
        let mut req: RequestBuilder = client.post(url);
        apply_request_headers(&mut req, profile, resolved_key, true);
        let _: &mut RequestBuilder = req.body(req_bytes.to_vec());
        req.send()
    })?;
    let content_type: String = resp.content_type().unwrap_or("").to_ascii_lowercase();
    let raw_bytes: &[u8] = resp.bytes();
    if raw_bytes.is_empty() {
        return Err(format!("{HTTP_ERR_EMPTY_BODY} from `{url}`"));
    }
    if content_type.contains(MIME_EVENT_STREAM) {
        let cursor: io::Cursor<&[u8]> = io::Cursor::new(raw_bytes);
        return read_provider_sse_stream_dispatch(
            profile.get_wire_api(),
            cursor,
            cancel_flag,
            on_chunk,
        );
    }
    let text_body: String = resp.text();
    let trimmed_body: &str = text_body.trim_start();
    if trimmed_body.is_empty() {
        return Err(format!("{HTTP_ERR_EMPTY_BODY} from `{url}`"));
    }
    if trimmed_body.starts_with(SSE_DATA_PREFIX) || trimmed_body.starts_with(SSE_EVENT_PREFIX) {
        let cursor: io::Cursor<&[u8]> = io::Cursor::new(raw_bytes);
        return read_provider_sse_stream_dispatch(
            profile.get_wire_api(),
            cursor,
            cancel_flag,
            on_chunk,
        );
    }
    let parsed: Value = from_str::<Value>(&text_body)
        .map_err(|err: Error| format!("invalid JSON response from `{url}`: {err}"))?;
    let result: ProviderStepResponse =
        parse_provider_response_detailed(profile.get_wire_api(), &parsed);
    if !result.get_reasoning_text().is_empty() {
        on_chunk(true, result.get_reasoning_text().as_str());
    }
    if !result.get_text().is_empty() {
        on_chunk(false, result.get_text().as_str());
    }
    Ok(result)
}

/// Executes a single streaming or buffered provider request with optional epoch-scoped `prompt_cache_key` metadata.
///
/// # Arguments
///
/// - `&HttpClient` - Reusable HTTP client handle.
/// - `&ModelProviderProfile` - Target custom model profile.
/// - `&str` - Resolved runtime API key string.
/// - `&[LlmChatMessage]` - Ordered conversation history.
/// - `&[Value]` - Function tool schema array.
/// - `ProviderDispatchControl<'_>` - Tuple `(request_stream, cancel_flag, epoch_meta, thread_id)`.
/// - `&mut ChunkFn` - Unified live callback invoked with `(is_reasoning, slice)`.
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Decoded provider step response or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
fn call_provider_once_streaming_dispatch_with_epoch<ChunkFn>(
    client: &HttpClient,
    profile: &ModelProviderProfile,
    resolved_key: &str,
    messages: &[LlmChatMessage],
    tools: &[Value],
    stream_ctrl: ProviderDispatchControl<'_>,
    on_chunk: &mut ChunkFn,
) -> Result<ProviderStepResponse, String>
where
    ChunkFn: FnMut(bool, &str),
{
    let (request_stream, cancel_flag, epoch_meta, thread_id): ProviderDispatchControl<'_> =
        stream_ctrl;
    let (url, mut payload): (String, Value) = build_provider_request_payload_with_scope(
        profile,
        messages,
        tools,
        request_stream,
        epoch_meta,
        thread_id,
    );
    apply_cached_provider_param_compat(profile, &mut payload);
    let mut attempt: usize = 0;
    loop {
        let req_bytes: Vec<u8> =
            to_vec(&payload).map_err(|err: Error| format!("encode LLM payload failed: {err}"))?;
        let step_res: Result<ProviderStepResponse, String> = send_encoded_provider_payload(
            client,
            profile,
            resolved_key,
            &url,
            &req_bytes,
            (request_stream, cancel_flag),
            on_chunk,
        );
        match step_res {
            Err(err_msg)
                if attempt < LLM_COMPAT_MAX_MUTATIONS
                    && !cancel_flag.load(Ordering::Acquire)
                    && try_mutate_payload_for_param_error(profile, &mut payload, &err_msg) =>
            {
                attempt = attempt.saturating_add(1);
            }
            other => return other,
        }
    }
}

/// Returns `true` when an upstream provider error indicates a transient HTTP 429/5xx or transport drop.
///
/// # Arguments
///
/// - `&str` - Formatted provider request error message.
///
/// # Returns
///
/// - `bool` - `true` when the error is safe to retry automatically.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn is_retryable_provider_error(err: &str) -> bool {
    is_retryable_transport_error(err)
        || RETRYABLE_HTTP_MARKERS
            .iter()
            .any(|marker: &&str| err.contains(marker))
}

/// Sleeps for `total_ms` milliseconds in short slices while checking `cancel_flag` for immediate abort.
///
/// # Arguments
///
/// - `u64` - Total backoff duration in milliseconds.
/// - `&AtomicBool` - Cooperative cancellation flag.
///
/// # Returns
///
/// - `bool` - `true` if cancelled before backoff elapsed, `false` if full backoff completed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn sleep_backoff_with_cancel(total_ms: u64, cancel_flag: &AtomicBool) -> bool {
    let mut remaining: u64 = total_ms;
    while remaining > 0 {
        if cancel_flag.load(Ordering::Acquire) {
            return true;
        }
        let slice_ms: u64 = remaining.min(PROVIDER_RETRY_CANCEL_POLL_MS);
        sleep(Duration::from_millis(slice_ms));
        remaining = remaining.saturating_sub(slice_ms);
    }
    cancel_flag.load(Ordering::Acquire)
}

/// Invokes `call_provider_once_streaming_dispatch_with_epoch` with automatic exponential backoff retries for transient 429/5xx/transport errors, returning `(result, transient_retries_performed)`.
///
/// # Arguments
///
/// - `&HttpClient` - Reusable HTTP client handle.
/// - `&ModelProviderProfile` - Target custom model profile.
/// - `&str` - Resolved runtime API key string.
/// - `&[LlmChatMessage]` - Ordered conversation history.
/// - `&[Value]` - Function tool schema array.
/// - `ProviderDispatchControl<'_>` - Tuple of `(request_stream, cancel_flag, epoch_meta, thread_id)`.
/// - `&mut ChunkFn` - Unified live callback invoked with `(false, visible_chunk)` or `(true, reasoning_chunk)`.
///
/// # Returns
///
/// - `(Result<ProviderStepResponse, String>, u32)` - Step outcome alongside the count of transient retries performed.
#[cfg(not(target_arch = "wasm32"))]
fn call_provider_with_retry_dispatch_counted<ChunkFn>(
    client: &HttpClient,
    profile: &ModelProviderProfile,
    resolved_key: &str,
    messages: &[LlmChatMessage],
    tools: &[Value],
    stream_ctrl: ProviderDispatchControl<'_>,
    on_chunk: &mut ChunkFn,
) -> (Result<ProviderStepResponse, String>, u32)
where
    ChunkFn: FnMut(bool, &str),
{
    let (_request_stream, cancel_flag, _epoch_meta, _thread_id): ProviderDispatchControl<'_> =
        stream_ctrl;
    let mut attempt: usize = 0;
    loop {
        let mut emitted_any: bool = false;
        let res: Result<ProviderStepResponse, String> =
            call_provider_once_streaming_dispatch_with_epoch(
                client,
                profile,
                resolved_key,
                messages,
                tools,
                stream_ctrl,
                &mut |is_reasoning: bool, slice: &str| {
                    emitted_any = true;
                    on_chunk(is_reasoning, slice);
                },
            );
        match res {
            Ok(ok_val) => return (Ok(ok_val), attempt as u32),
            Err(err_msg) => {
                if emitted_any
                    || attempt >= MAX_PROVIDER_TRANSIENT_RETRIES
                    || cancel_flag.load(Ordering::Acquire)
                    || !is_retryable_provider_error(&err_msg)
                {
                    return (Err(err_msg), attempt as u32);
                }
                let backoff_ms: u64 = PROVIDER_RETRY_BACKOFF_MS
                    .get(attempt)
                    .copied()
                    .unwrap_or(1_000);
                attempt += 1;
                if sleep_backoff_with_cancel(backoff_ms, cancel_flag) {
                    return (Err(err_msg), attempt as u32);
                }
            }
        }
    }
}

/// Normalizes empty or duplicate `tool_call_id`s across a single assistant tool-call batch so every tool call maps 1:1 with its tool result or pending approval.
///
/// # Arguments
///
/// - `&mut [LlmToolCall]` - Mutable batch of tool calls emitted in one LLM step.
/// - `usize` - Zero-based step index used for deterministic fallback IDs.
#[cfg(not(target_arch = "wasm32"))]
fn normalize_tool_call_ids(calls: &mut [LlmToolCall], step_idx: usize) {
    let mut seen: HashSet<String> = HashSet::with_capacity(calls.len());
    for (idx, call) in calls.iter_mut().enumerate() {
        let trimmed: String = call.get_call_id().trim().to_string();
        let assigned: String = if trimmed.is_empty() || !seen.insert(trimmed.clone()) {
            let mut seq: usize = idx + 1;
            loop {
                let candidate: String = format!("call-{}-{seq}", step_idx + 1);
                if seen.insert(candidate.clone()) {
                    break candidate;
                }
                seq = seq.saturating_add(1);
            }
        } else {
            trimmed
        };
        call.set_call_id(assigned);
    }
}

/// Appends an auto-continuation prompt to `convo` while maintaining strict role alternation and preserving any assistant thinking blocks across OpenAI, Anthropic, and Gemini wire protocols.
///
/// # Arguments
///
/// - `&mut Vec<LlmChatMessage>` - Active protocol-level conversation history.
/// - `&str` - Non-tool assistant text emitted before stopping prematurely (may be empty).
/// - `&str` - Accumulated reasoning text from the premature step (may be empty).
/// - `&[LlmThinkingBlock]` - Provider thinking blocks from the premature step (may be empty).
/// - `&str` - Concise actionable continuation instruction.
#[cfg(not(target_arch = "wasm32"))]
fn append_continuation_nudge(
    convo: &mut Vec<LlmChatMessage>,
    assistant_text: &str,
    reasoning_text: &str,
    thinking_blocks: &[LlmThinkingBlock],
    nudge_prompt: &str,
) {
    if !assistant_text.trim().is_empty() {
        let mut assistant_msg: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Assistant, assistant_text.to_string());
        if !reasoning_text.is_empty() {
            assistant_msg.set_reasoning_content(reasoning_text.to_string());
        }
        if !thinking_blocks.is_empty() {
            assistant_msg.set_thinking_blocks(thinking_blocks.to_vec());
        }
        convo.push(assistant_msg);
        convo.push(LlmChatMessage::new(
            LlmMessageRole::User,
            nudge_prompt.to_string(),
        ));
        return;
    }
    if let Some(last) = convo.last_mut()
        && last.get_role() == LlmMessageRole::User
    {
        let merged: String = if last.get_content().trim().is_empty() {
            nudge_prompt.to_string()
        } else {
            format!("{}\n\n{nudge_prompt}", last.get_content())
        };
        let _: &mut LlmChatMessage = last.set_content(merged);
        return;
    }
    if convo
        .last()
        .is_some_and(|m: &LlmChatMessage| m.get_role() == LlmMessageRole::Tool)
    {
        convo.push(LlmChatMessage::new(
            LlmMessageRole::Assistant,
            MSG_EMPTY_STEP_PLACEHOLDER.to_string(),
        ));
    }
    convo.push(LlmChatMessage::new(
        LlmMessageRole::User,
        nudge_prompt.to_string(),
    ));
}

/// Prepares a cloned conversation snapshot for a final no-tool wrap-up synthesis call after hitting `MAX_AGENT_TOOL_STEPS`, preserving strict wire alternation.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Current protocol conversation history.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Outgoing message sequence carrying the wrap-up synthesis directive.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn prepare_step_limit_wrapup_messages(convo: &[LlmChatMessage]) -> Vec<LlmChatMessage> {
    let mut out: Vec<LlmChatMessage> = Vec::with_capacity(convo.len().saturating_add(1));
    out.extend(convo.iter().cloned());
    out.push(LlmChatMessage::new(
        LlmMessageRole::User,
        MSG_STEP_LIMIT_WRAPUP_PROMPT.to_string(),
    ));
    out
}

/// Snapshots a system-free `suspended_convo` when pausing for HITL approval, guaranteeing every non-pending call in `calls` has a matching `Tool` result entry.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Current full conversation including leading system messages.
/// - `&[LlmToolCall]` - Complete tool-call batch from the suspended assistant turn.
/// - `&[LlmPendingApproval]` - Pending approvals awaiting user resolution.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Clean system-free suspended conversation ready for lossless resume after approvals resolve.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn snapshot_suspended_convo(
    convo: &[LlmChatMessage],
    calls: &[LlmToolCall],
    pending_approvals: &[LlmPendingApproval],
) -> Vec<LlmChatMessage> {
    let mut suspended: Vec<LlmChatMessage> = convo
        .iter()
        .skip_while(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::System)
        .cloned()
        .collect();
    let pending_ids: HashSet<&str> = pending_approvals
        .iter()
        .map(|apr: &LlmPendingApproval| apr.get_tool_call_id().as_str())
        .collect();
    let existing_tool_ids: HashSet<String> = suspended
        .iter()
        .rev()
        .take_while(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::Tool)
        .map(|m: &LlmChatMessage| m.get_tool_call_id().clone())
        .collect();
    for call in calls.iter() {
        let cid: &str = call.get_call_id().as_str();
        if !pending_ids.contains(cid) && !existing_tool_ids.contains(cid) {
            let mut cancelled_msg: LlmChatMessage = LlmChatMessage::new(
                LlmMessageRole::Tool,
                format_tool_error_json(ERR_TOOL_CANCELLED_CODE, MSG_TOOL_CANCELLED_BEFORE_EXEC),
            );
            cancelled_msg.set_tool_call_id(call.get_call_id().clone());
            cancelled_msg.set_tool_name(call.get_name().clone());
            suspended.push(cancelled_msg);
        }
    }
    suspended
}

/// Runs a complete multi-turn agentic LLM turn with active plugin tool schemas, full `client_*` control handler, resilient tool-call recovery, doom-loop protection, and live SSE streaming.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
/// - `(&[PluginToolSpec], Option<&str>, Option<&ClientControlHandler>)` - Tuple of `(active_plugin_tools, optional_custom_system_persona, optional_client_control_handler)`.
/// - `&AtomicBool` - Cancellation flag checked between SSE chunks, retries, and tool steps.
/// - `EventFn` - Live streaming event callback receiving incremental Markdown deltas and tool status.
/// - `PluginFn` - Callback routing non-core plugin tool calls to active plugins.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, pending approvals, and mutation flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_agent_turn_streaming_with_client_control<EventFn, PluginFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    control_context: (
        &[PluginToolSpec],
        Option<&str>,
        Option<&ClientControlHandler>,
    ),
    cancel_flag: &AtomicBool,
    on_event: EventFn,
    plugin_dispatch: PluginFn,
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    let mut charter: TaskCharter = TaskCharter::default();
    let blackboard: CoordinationBlackboard = CoordinationBlackboard::default();
    run_agent_turn_streaming_coordinated(
        engine,
        profile,
        history,
        control_context,
        (
            &mut charter,
            &blackboard,
            AgentCoordinationRole::Builder,
            0,
            DEFAULT_AUTO_COMPACT_THRESHOLD_PCT,
        ),
        (cancel_flag, on_event, plugin_dispatch),
    )
}

/// WebAssembly stub returning an unsupported error for native client-control streaming LLM execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
/// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
/// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
/// - `(&[PluginToolSpec], Option<&str>, Option<&ClientControlHandler>)` - Plugin tool schemas, optional persona, and optional client control handler (unused on WebAssembly).
/// - `&AtomicBool` - Cancellation flag (unused on WebAssembly).
/// - `EventFn` - Streaming event callback (unused on WebAssembly).
/// - `PluginFn` - Plugin tool dispatch callback (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn run_agent_turn_streaming_with_client_control<EventFn, PluginFn>(
    _engine: &AgentRuntimeEngine,
    _profile: &ModelProviderProfile,
    _history: &[LlmChatMessage],
    _control_context: (
        &[PluginToolSpec],
        Option<&str>,
        Option<&ClientControlHandler>,
    ),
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

/// Computes live context occupancy percentage (`0..=100`) using `max(last_prompt_tokens, estimate_messages_tokens(convo))` against `effective_window`.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Current protocol conversation messages.
/// - `u32` - Most recently reported upstream prompt token count (`0` when unknown or freshly compacted).
/// - `u64` - Effective context window size in tokens.
///
/// # Returns
///
/// - `u8` - Live occupancy percentage clamped to `0..=100`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn compute_live_occupancy_pct(
    convo: &[LlmChatMessage],
    last_prompt_tokens: u32,
    effective_window: u64,
) -> u8 {
    let est_tokens: u64 = estimate_messages_tokens(convo);
    let live_tokens: u64 = u64::from(last_prompt_tokens).max(est_tokens);
    live_tokens
        .saturating_mul(100)
        .checked_div(effective_window.max(1))
        .unwrap_or(0)
        .min(100) as u8
}

/// Applies optional sub-agent delegation `depth` and `allowed_tools` allowlist filtering to emitted tool schemas without touching frozen snapshot state.
///
/// # Arguments
///
/// - `&[Value]` - Candidate emitted tool schemas.
/// - `AgentCoordinationRole` - Active agent role governing domain authorization.
/// - `u8` - Sub-agent delegation depth (`0` = root).
/// - `&[String]` - Optional exact tool-name allowlist (empty retains all authorized tools).
/// - `&[PluginToolSpec]` - Active plugin tool specifications for domain classification.
///
/// # Returns
///
/// - `Vec<Value>` - Filtered tool schemas preserving canonical ordering.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn filter_tools_by_subagent_limits(
    schemas: &[Value],
    role: AgentCoordinationRole,
    depth: u8,
    allowed_tools: &[String],
    plugin_tools: &[PluginToolSpec],
) -> Vec<Value> {
    let base: Vec<Value> = if depth > 0 {
        filter_tools_for_turn_at_depth(schemas, role, depth, "", &[], plugin_tools)
            .get_tools()
            .iter()
            .filter(|schema: &&Value| {
                let name: &str = schema
                    .pointer(JPTR_FUNCTION_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                !(depth >= MAX_DELEGATION_DEPTH
                    && matches!(
                        name,
                        HARNESS_TOOL_SPAWN_SUBAGENT | HARNESS_TOOL_FORK_SUBAGENT
                    ))
            })
            .cloned()
            .collect()
    } else {
        schemas
            .iter()
            .filter(|schema: &&Value| {
                schema
                    .pointer(JPTR_FUNCTION_NAME)
                    .and_then(|v: &Value| v.as_str())
                    != Some(HARNESS_TOOL_SUBAGENT_REPORT)
            })
            .cloned()
            .collect()
    };
    if allowed_tools.is_empty() {
        return base;
    }
    base.into_iter()
        .filter(|schema: &Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .is_some_and(|name: &str| {
                    allowed_tools
                        .iter()
                        .any(|allow: &String| allow.as_str() == name)
                })
        })
        .collect()
}

/// Generates a bounded structured handover summary for archived pre-compaction turns via a single non-streaming LLM call without tools.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target model profile configured by the user.
/// - `&[LlmChatMessage]` - Ordered older conversation turns to summarize.
/// - `&TaskCharter` - Active session charter providing goal and constraint context.
/// - `u64` - Maximum output summary budget in tokens (`<= min(0.2 * L_soft, 25_000)`).
/// - `&AtomicBool` - Cooperative cancellation flag for aborting stale background compaction jobs.
///
/// # Returns
///
/// - `Result<String, String>` - Bounded UTF-8-safe summary Markdown or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn summarize_compaction_slice_with_llm(
    profile: &ModelProviderProfile,
    older: &[LlmChatMessage],
    charter: &TaskCharter,
    summary_budget_tokens: u64,
    cancel_flag: &AtomicBool,
) -> Result<String, String> {
    profile.validate()?;
    let resolved_key: String = resolve_profile_api_key(profile);
    let client: HttpClient = build_llm_http_client(LLM_HTTP_TIMEOUT_SECS);
    let mut sys_msgs: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::System,
        COMPACT_ASYNC_SYSTEM_PROMPT.to_string(),
    )];
    let charter_summary: String = charter.render_worker_summary(DEFAULT_WORKER_CHARTER_MAX_TOKENS);
    if !charter_summary.is_empty() {
        sys_msgs.push(LlmChatMessage::new(LlmMessageRole::System, charter_summary));
    }
    let temp_log: SessionEventLog =
        SessionEventLog::from_llm_messages("compact-slice".to_string(), older, 0);
    let surface: Vec<ProjectedSurfaceMessage> = temp_log.project_surface();
    let msgs: Vec<LlmChatMessage> =
        ContextCompactor::build_prefix_replay_request(&sys_msgs, &surface, None);
    let resp: ProviderStepResponse = call_provider_once_streaming_dispatch_with_epoch(
        &client,
        profile,
        &resolved_key,
        &msgs,
        &[],
        (false, cancel_flag, None, None),
        &mut |_: bool, _: &str| {},
    )?;
    let trimmed: &str = resp.get_text().trim();
    if trimmed.is_empty() {
        return Err(ERR_COMPACT_EMPTY_SUMMARY.to_string());
    }
    let normalized: String = match CompactionPolicy::validate_summary(trimmed) {
        Ok(valid_block) => valid_block,
        Err(_) => trimmed.to_string(),
    };
    let max_chars: usize = summary_budget_tokens
        .max(COMPACT_ASYNC_SUMMARY_MIN_TOKENS)
        .saturating_mul(COORD_CHARS_PER_TOKEN as u64) as usize;
    if normalized.chars().count() <= max_chars {
        Ok(normalized)
    } else {
        let byte_end: usize = normalized
            .char_indices()
            .nth(max_chars)
            .map(|(idx, _): (usize, char)| idx)
            .unwrap_or(normalized.len());
        Ok(format!("{}{COORD_ELLIPSIS}", &normalized[..byte_end]))
    }
}

/// Executes a single isolated DSH harness subagent turn (`spawn_subagent` or `fork_subagent`) using non-generic trait-object callbacks to stream live child events and guarantee bounded monomorphization.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active workspace runtime engine.
/// - `&ModelProviderProfile` - Active model provider profile.
/// - `&[LlmChatMessage]` - Initial child conversation history (`Spawn` fresh window or `Fork` inherited prefix).
/// - `(&[PluginToolSpec], Option<&str>, Option<&ClientControlHandler>)` - Active plugin tools, custom persona, and optional client control handler.
/// - `(&CoordinationBlackboard, AgentCoordinationRole, Option<&FrozenPromptSnapshot>, SubAgentTurnLimits)` - Coordination context, optional shared parent prompt snapshot for `Fork`, and child guardrails.
/// - `(&AtomicBool, &str)` - Shared cancellation flag and deterministic child subagent identifier.
/// - `SubAgentCallbackPair<'_>` - Live parent stream event callback and real plugin tool executor.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Completed child turn result or execution error.
#[cfg(not(target_arch = "wasm32"))]
fn execute_harness_subagent_turn(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    child_history: &[LlmChatMessage],
    control_context: (
        &[PluginToolSpec],
        Option<&str>,
        Option<&ClientControlHandler>,
    ),
    coord_and_limits: (
        &CoordinationBlackboard,
        AgentCoordinationRole,
        Option<&FrozenPromptSnapshot>,
        SubAgentTurnLimits,
    ),
    cancel_and_agent: (&AtomicBool, &str),
    callbacks: SubAgentCallbackPair<'_>,
) -> Result<LlmAgentTurnResult, String> {
    let (blackboard, role, shared_snapshot, limits): (
        &CoordinationBlackboard,
        AgentCoordinationRole,
        Option<&FrozenPromptSnapshot>,
        SubAgentTurnLimits,
    ) = coord_and_limits;
    let (cancel_flag, agent_id): (&AtomicBool, &str) = cancel_and_agent;
    let (on_parent_event, on_plugin): SubAgentCallbackPair<'_> = callbacks;
    let mut child_charter: TaskCharter = TaskCharter::default();
    let event_cb: &mut dyn FnMut(LlmStreamEvent) = &mut |ev: LlmStreamEvent| match ev {
        LlmStreamEvent::SubagentStarted(_)
        | LlmStreamEvent::SubagentFinished(_)
        | LlmStreamEvent::SubagentEvent { .. } => {
            on_parent_event(ev);
        }
        LlmStreamEvent::Delta(_)
        | LlmStreamEvent::ReasoningDelta(_)
        | LlmStreamEvent::ToolStarted(_)
        | LlmStreamEvent::CallStarted(_)
        | LlmStreamEvent::CallFinished(_)
        | LlmStreamEvent::DynamicUiMounted(_)
        | LlmStreamEvent::CharterUpdated(_)
        | LlmStreamEvent::MetricsUpdated(_) => {
            on_parent_event(LlmStreamEvent::SubagentEvent {
                agent_id: agent_id.to_string(),
                event: Box::new(ev),
            });
        }
        LlmStreamEvent::PromptEpochRefreshed(_)
        | LlmStreamEvent::TurnCheckpoint(_)
        | LlmStreamEvent::Completed(_) => {}
    };
    run_agent_turn_streaming_with_limits(
        engine,
        profile,
        child_history,
        control_context,
        (&mut child_charter, blackboard, role, 0, 80),
        (shared_snapshot, Some(&limits)),
        (cancel_flag, event_cb, on_plugin),
    )
}

/// Runs the two-stage DSH non-destructive context harness compaction pipeline over `harness_log` and projects the updated surface back into `convo`.
///
/// Stage 1 executes pressure-gated deterministic middle-pruning (`ToolResultPruner`) without mutating raw events; when pressure recovers below threshold on non-overflow turns, Stage 2 is short-circuited completely.
/// Stage 2 executes ratio-scaled 8-section structured compaction (`ContextCompactor`) with atomic tool-call/result boundary protection and prefix KV-cache replay.
///
/// # Arguments
///
/// - `&mut SessionEventLog` - Append-only session event log (raw events remain immutable).
/// - `&mut Vec<LlmChatMessage>` - Active model-facing conversation buffer (leading system messages preserved).
/// - `&mut CoordinationMetrics` - Live coordination metrics updated with pruned and compacted token savings.
/// - `(&str, u64, u8, bool)` - Tuple `(model_id, effective_window, compact_threshold_pct, force_overflow)`.
/// - `Option<(&Path, &str, &str)>` - Optional `(data_dir, thread_id, trigger)` archiving replaced turns once to disk.
///
/// # Returns
///
/// - `(bool, bool)` - Tuple `(surface_changed, recovered_by_pruner_only)`.
#[cfg(not(target_arch = "wasm32"))]
fn compact_convo_to_budget(
    harness_log: &mut SessionEventLog,
    convo: &mut Vec<LlmChatMessage>,
    metrics: &mut CoordinationMetrics,
    budget_ctx: (&str, u64, u8, bool),
    archive_ctx: Option<(&Path, &str, &str)>,
) -> (bool, bool) {
    let (model_id, effective_window, compact_threshold_pct, force_overflow): (&str, u64, u8, bool) =
        budget_ctx;
    let now_ms: u64 = current_llm_epoch_ms();
    let sys_end: usize = convo
        .iter()
        .take_while(|msg: &&LlmChatMessage| msg.get_role() == LlmMessageRole::System)
        .count();
    let sys_msgs: Vec<LlmChatMessage> = convo[..sys_end].to_vec();
    let sys_tokens: u64 = SessionEventLog::estimate_messages_tokens(&sys_msgs);
    let threshold_ratio: f32 =
        (f32::from(compact_threshold_pct.clamp(COMPACT_MIN_THRESHOLD_PCT, 95))) / 100.0;
    let mut policy: CompactionPolicy = CompactionPolicy::default();
    let _: &mut CompactionPolicy = policy.set_threshold_ratio(threshold_ratio);
    let pruner_cfg: ToolResultPrunerConfig = ToolResultPrunerConfig::default();
    let prune_out: ToolResultPruneOutcome = ToolResultPruner::prune_under_pressure(
        harness_log,
        &pruner_cfg,
        &policy,
        (model_id, effective_window, sys_tokens, now_ms, true),
    );
    let mut changed: bool = false;
    if prune_out.get_pruned_count() > 0 {
        let next_fold_saved: u64 = metrics
            .get_folded_tokens_saved()
            .saturating_add(prune_out.get_saved_tokens());
        let _: &mut CoordinationMetrics = metrics.set_folded_tokens_saved(next_fold_saved);
        let mut rebuilt: Vec<LlmChatMessage> = sys_msgs.clone();
        rebuilt.extend(harness_log.project_llm_messages());
        *convo = rebuilt;
        changed = true;
        if prune_out.get_recovered_without_llm() && !force_overflow {
            return (true, true);
        }
    }
    let before_msgs: Vec<LlmChatMessage> = harness_log.project_llm_messages();
    let before_tokens: u64 = SessionEventLog::estimate_messages_tokens(&before_msgs);
    let compact_res: Result<bool, String> = ContextCompactor::compact_log_with(
        harness_log,
        &sys_msgs,
        &policy,
        (model_id, effective_window, now_ms, true),
        |_req_msgs: &[LlmChatMessage]| Err("deterministic_inner_compact".to_string()),
    );
    if matches!(compact_res, Ok(true)) {
        if let Some((dir, tid, trigger)) = archive_ctx {
            let entries: Vec<ArchivedTranscriptEntry> =
                transcript_entries_from_llm_messages(&before_msgs, 0);
            if !entries.is_empty() {
                let _: Result<ArchivedTranscriptSegment, String> =
                    SessionSnapshotStore::append_transcript_segment(
                        dir, tid, trigger, entries, now_ms,
                    );
            }
        }
        let after_msgs: Vec<LlmChatMessage> = harness_log.project_llm_messages();
        let after_tokens: u64 = SessionEventLog::estimate_messages_tokens(&after_msgs);
        let saved_compact: u64 = before_tokens.saturating_sub(after_tokens);
        if saved_compact > 0 {
            let next_saved: u64 = metrics
                .get_compaction_tokens_saved()
                .saturating_add(saved_compact);
            let _: &mut CoordinationMetrics = metrics.set_compaction_tokens_saved(next_saved);
        }
        let mut rebuilt: Vec<LlmChatMessage> = sys_msgs;
        rebuilt.extend(after_msgs);
        *convo = rebuilt;
        changed = true;
    }
    (changed, false)
}

/// Replaces the contiguous leading `LlmMessageRole::System` slice of `convo` with `new_sys` while preserving every subsequent message verbatim.
///
/// # Arguments
///
/// - `&mut Vec<LlmChatMessage>` - Mutable conversation buffer.
/// - `Vec<LlmChatMessage>` - Replacement leading system messages.
#[cfg(not(target_arch = "wasm32"))]
fn replace_leading_system_messages(convo: &mut Vec<LlmChatMessage>, new_sys: Vec<LlmChatMessage>) {
    let sys_end: usize = convo
        .iter()
        .take_while(|msg: &&LlmChatMessage| msg.get_role() == LlmMessageRole::System)
        .count();
    let _: Vec<LlmChatMessage> = convo.splice(..sys_end, new_sys).collect();
}

/// Shared inner mid-turn DSH compaction and epoch-flush helper used identically by both budget/hard-overflow compaction and HTTP-400 context-overflow retries.
///
/// Runs the non-destructive DSH two-stage pipeline (`ToolResultPruner` -> `ContextCompactor`), short-circuiting epoch flush when pressure recovers via deterministic tool-result pruning alone, and omitting KV-cache-busting mission anchors.
///
/// # Arguments
///
/// - `&mut SessionEventLog` - Append-only session event log.
/// - `&mut Vec<LlmChatMessage>` - Mutable conversation buffer.
/// - `&mut Vec<Value>` - Mutable active tool schema array.
/// - `&mut FrozenPromptSnapshot` - Mutable active prompt snapshot.
/// - `&mut bool` - Mutable `snapshot_committed` flag reset to `false` when prompt epoch refreshes.
/// - `(&mut TaskCharter, &mut CoordinationMetrics, &str, u64, u8, bool)` - Tuple `(charter, metrics, model_id, effective_window, compact_threshold_pct, force_overflow)`.
/// - `(&AgentRuntimeEngine, &[PluginToolSpec], Option<&str>, AgentCoordinationRole)` - Live rebuild context.
///
/// # Returns
///
/// - `bool` - `true` when pruning or compaction reduced active context surface.
#[cfg(not(target_arch = "wasm32"))]
fn flush_inner_compaction_epoch(
    harness_log: &mut SessionEventLog,
    convo: &mut Vec<LlmChatMessage>,
    all_tools: &mut Vec<Value>,
    active_snapshot: &mut FrozenPromptSnapshot,
    snapshot_committed: &mut bool,
    coord: (
        &mut TaskCharter,
        &mut CoordinationMetrics,
        &str,
        u64,
        u8,
        bool,
    ),
    rebuild_ctx: (
        &AgentRuntimeEngine,
        &[PluginToolSpec],
        Option<&str>,
        AgentCoordinationRole,
    ),
) -> bool {
    let (charter, metrics, model_id, effective_window, compact_threshold_pct, force_overflow): (
        &mut TaskCharter,
        &mut CoordinationMetrics,
        &str,
        u64,
        u8,
        bool,
    ) = coord;
    let (engine, plugin_tools, custom_system_persona, role): (
        &AgentRuntimeEngine,
        &[PluginToolSpec],
        Option<&str>,
        AgentCoordinationRole,
    ) = rebuild_ctx;
    let archive_dir: Option<PathBuf> = engine
        .user_home()
        .map(|home: PathBuf| home.join(AGENT_CONFIG_DIR_NAME));
    let archive_tid: &str = if active_snapshot.get_transcript_thread_id().is_empty() {
        DEFAULT_TRANSCRIPT_THREAD_ID
    } else {
        active_snapshot.get_transcript_thread_id().as_str()
    };
    let archive_trigger: &str = if force_overflow {
        COMPACT_TRIGGER_INNER_OVERFLOW
    } else {
        COMPACT_TRIGGER_INNER
    };
    let (compacted, pruner_only): (bool, bool) = compact_convo_to_budget(
        harness_log,
        convo,
        metrics,
        (
            model_id,
            effective_window,
            compact_threshold_pct,
            force_overflow,
        ),
        archive_dir
            .as_deref()
            .map(|dir: &Path| (dir, archive_tid, archive_trigger)),
    );
    if !compacted && !force_overflow {
        return false;
    }
    charter.record_compaction();
    if pruner_only && !force_overflow {
        return true;
    }
    let next_epoch: u64 = active_snapshot.get_prompt_epoch().saturating_add(1);
    let mut refreshed: FrozenPromptSnapshot = build_frozen_prompt_snapshot(
        engine,
        plugin_tools,
        custom_system_persona,
        role,
        (effective_window, next_epoch, true, current_llm_epoch_ms()),
    );
    let _: &mut FrozenPromptSnapshot =
        refreshed.set_transcript_thread_id(active_snapshot.get_transcript_thread_id().clone());
    let new_sys: Vec<LlmChatMessage> = compose_system_context_from_snapshot(&refreshed);
    replace_leading_system_messages(convo, new_sys);
    *all_tools = refreshed.get_frozen_tool_schemas().clone();
    let next_refresh: u64 = metrics.get_prompt_refresh_count().saturating_add(1);
    let _: &mut CoordinationMetrics = metrics.set_prompt_refresh_count(next_refresh);
    *active_snapshot = refreshed;
    *snapshot_committed = false;
    true
}

/// Runs a complete societal-rule coordinated multi-turn LLM execution without a pre-existing frozen prompt snapshot (delegates to `run_agent_turn_streaming_with_snapshot`).
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
/// - `(&[PluginToolSpec], Option<&str>, Option<&ClientControlHandler>)` - Active plugin tool specs, optional user persona, and optional client control handler.
/// - `(&mut TaskCharter, &CoordinationBlackboard, AgentCoordinationRole, u8, u8)` - Coordination tuple `(charter, blackboard, role, occupancy_pct, compact_threshold_pct)`.
/// - `(&AtomicBool, EventFn, PluginFn)` - Execution tuple `(cancel_flag, stream_event_callback, plugin_dispatch_callback)`.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, coordination metrics, updated charter, and execution trace records.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_agent_turn_streaming_coordinated<EventFn, PluginFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    control_context: (
        &[PluginToolSpec],
        Option<&str>,
        Option<&ClientControlHandler>,
    ),
    coord_context: (
        &mut TaskCharter,
        &CoordinationBlackboard,
        AgentCoordinationRole,
        u8,
        u8,
    ),
    callbacks: (&AtomicBool, EventFn, PluginFn),
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    run_agent_turn_streaming_with_snapshot(
        engine,
        profile,
        history,
        control_context,
        coord_context,
        None,
        callbacks,
    )
}

/// Runs a complete societal-rule coordinated multi-turn LLM execution pinned to `initial_snapshot` (freezing after the first answered request of each window and flushing atomically across inner compaction).
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
/// - `(&[PluginToolSpec], Option<&str>, Option<&ClientControlHandler>)` - Active plugin tool specs, optional user persona, and optional client control handler.
/// - `(&mut TaskCharter, &CoordinationBlackboard, AgentCoordinationRole, u8, u8)` - Coordination tuple `(charter, blackboard, role, occupancy_pct, compact_threshold_pct)`.
/// - `Option<&FrozenPromptSnapshot>` - Optional per-session frozen prompt snapshot from the current compaction window.
/// - `(&AtomicBool, EventFn, PluginFn)` - Execution tuple `(cancel_flag, stream_event_callback, plugin_dispatch_callback)`.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, coordination metrics, updated charter, committed prompt snapshot, and execution trace records.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_agent_turn_streaming_with_snapshot<EventFn, PluginFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    control_context: (
        &[PluginToolSpec],
        Option<&str>,
        Option<&ClientControlHandler>,
    ),
    coord_context: (
        &mut TaskCharter,
        &CoordinationBlackboard,
        AgentCoordinationRole,
        u8,
        u8,
    ),
    initial_snapshot: Option<&FrozenPromptSnapshot>,
    callbacks: (&AtomicBool, EventFn, PluginFn),
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    run_agent_turn_streaming_with_limits(
        engine,
        profile,
        history,
        control_context,
        coord_context,
        (initial_snapshot, None),
        callbacks,
    )
}

/// Returns the trimmed non-empty `transcript_thread_id` carried by `snapshot`, if present.
///
/// # Arguments
///
/// - `&FrozenPromptSnapshot` - Active frozen prompt snapshot.
///
/// # Returns
///
/// - `Option<String>` - Owned trimmed thread identifier when non-empty.
#[cfg(not(target_arch = "wasm32"))]
fn active_snapshot_thread_scope(snapshot: &FrozenPromptSnapshot) -> Option<String> {
    let trimmed: &str = snapshot.get_transcript_thread_id().trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Computes a deterministic 64-bit FNV-1a digest over `cache_key`, `tools`, and the first `msg_limit` messages of `convo` to detect unintended local prefix drift between consecutive LLM steps.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Active protocol conversation history.
/// - `&[Value]` - Active top-level tool schema array.
/// - `&str` - Active `prompt_cache_key` routing value.
/// - `usize` - Number of leading messages included in the prefix digest.
///
/// # Returns
///
/// - `u64` - 64-bit FNV-1a digest of the serialized outgoing prefix.
#[cfg(not(target_arch = "wasm32"))]
fn hash_step_prefix(
    convo: &[LlmChatMessage],
    tools: &[Value],
    cache_key: &str,
    msg_limit: usize,
) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    hash = fnv1a_update(hash, cache_key.as_bytes());
    hash = fnv1a_update(hash, CACHE_KEY_SEP_RECORD);
    hash = fnv1a_update(hash, &(tools.len() as u64).to_le_bytes());
    for schema in tools.iter() {
        let encoded: String = to_string(schema).unwrap_or_default();
        hash = fnv1a_update(hash, encoded.as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
    }
    hash = fnv1a_update(hash, CACHE_KEY_SEP_RECORD);
    for msg in convo.iter().take(msg_limit) {
        let role_tag: u8 = match msg.get_role() {
            LlmMessageRole::System => 0,
            LlmMessageRole::User => 1,
            LlmMessageRole::Assistant => 2,
            LlmMessageRole::Tool => 3,
        };
        hash = fnv1a_update(hash, &[role_tag]);
        hash = fnv1a_update(hash, msg.get_content().as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
        hash = fnv1a_update(hash, msg.get_reasoning_content().as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
        hash = fnv1a_update(hash, msg.get_tool_call_id().as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
        hash = fnv1a_update(hash, msg.get_tool_name().as_bytes());
        hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
        for tb in msg.get_thinking_blocks().iter() {
            hash = fnv1a_update(hash, tb.get_kind().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, tb.get_thinking().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, tb.get_signature().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, tb.get_data().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
        }
        for tc in msg.get_tool_calls().iter() {
            hash = fnv1a_update(hash, tc.get_call_id().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, tc.get_name().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, tc.get_arguments_json().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, tc.get_thought_signature().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
        }
        for att in msg.get_attachments().iter() {
            hash = fnv1a_update(hash, att.get_filename().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, att.get_mime_type().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, att.get_text_extract().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
            hash = fnv1a_update(hash, att.get_base64_data().as_bytes());
            hash = fnv1a_update(hash, CACHE_KEY_SEP_UNIT);
        }
        hash = fnv1a_update(hash, CACHE_KEY_SEP_RECORD);
    }
    hash
}

/// Checks a completed step's server-reported cache usage against the previous step's prompt length and updates prefix-break and wasted-miss counters without modifying server `cache_read_tokens` or `total_prompt_tokens`.
///
/// # Arguments
///
/// - `&mut CoordinationMetrics` - Mutable turn metrics updated when a drop is detected.
/// - `u64` - Current step server-reported total prompt tokens.
/// - `u64` - Current step server-reported cache-read tokens.
/// - `u64` - Current step server-reported cache-creation tokens.
/// - `&mut u64` - Previous step server-reported prompt tokens (reset on compaction).
/// - `&mut bool` - Tracks whether cache telemetry has been observed in this epoch.
#[cfg(not(target_arch = "wasm32"))]
fn record_step_cache_prefix_telemetry(
    metrics: &mut CoordinationMetrics,
    step_prompt: u64,
    step_cache_read: u64,
    step_cache_create: u64,
    prev_prompt: &mut u64,
    saw_cache_telemetry: &mut bool,
) {
    if step_cache_read > 0 || step_cache_create > 0 {
        *saw_cache_telemetry = true;
    }
    if *saw_cache_telemetry
        && step_prompt > 0
        && *prev_prompt > CACHE_PREFIX_BREAK_ALIGN_SLACK_TOKENS
    {
        let expected_min: u64 = prev_prompt.saturating_sub(CACHE_PREFIX_BREAK_ALIGN_SLACK_TOKENS);
        if step_cache_read < expected_min {
            let wasted: u64 = expected_min.saturating_sub(step_cache_read);
            let next_breaks: u64 = metrics.get_cache_prefix_breaks().saturating_add(1);
            let next_wasted: u64 = metrics
                .get_cache_wasted_miss_tokens()
                .saturating_add(wasted);
            let _: &mut CoordinationMetrics = metrics
                .set_cache_prefix_breaks(next_breaks)
                .set_cache_wasted_miss_tokens(next_wasted);
        }
    }
    if step_prompt > 0 {
        *prev_prompt = step_prompt;
    }
}

/// Runs a complete societal-rule coordinated multi-turn LLM execution with optional frozen prompt snapshot and sub-agent execution limits (`allowed_tools`, `max_tool_rounds`, `token_budget`, `depth`).
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine executing workspace tools.
/// - `&ModelProviderProfile` - User-configured custom model profile.
/// - `&[LlmChatMessage]` - Conversation message history ending with the latest user turn.
/// - `(&[PluginToolSpec], Option<&str>, Option<&ClientControlHandler>)` - Active plugin tool specs, optional user persona, and optional client control handler.
/// - `(&mut TaskCharter, &CoordinationBlackboard, AgentCoordinationRole, u8, u8)` - Coordination tuple `(charter, blackboard, role, occupancy_pct, compact_threshold_pct)`.
/// - `SnapshotAndLimits<'_>` - Optional `(initial_snapshot, limits)` tuple enforcing prompt freezing and sub-agent ceilings.
/// - `(&AtomicBool, EventFn, PluginFn)` - Execution tuple `(cancel_flag, stream_event_callback, plugin_dispatch_callback)`.
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Final assistant Markdown, token stats, coordination metrics, updated charter, committed prompt snapshot, and execution trace records.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_agent_turn_streaming_with_limits<EventFn, PluginFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    control_context: (
        &[PluginToolSpec],
        Option<&str>,
        Option<&ClientControlHandler>,
    ),
    coord_context: (
        &mut TaskCharter,
        &CoordinationBlackboard,
        AgentCoordinationRole,
        u8,
        u8,
    ),
    snapshot_and_limits: SnapshotAndLimits<'_>,
    callbacks: (&AtomicBool, EventFn, PluginFn),
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    let (initial_snapshot, limits): (Option<&FrozenPromptSnapshot>, Option<&SubAgentTurnLimits>) =
        snapshot_and_limits;
    let depth: u8 = limits.map_or(0, SubAgentTurnLimits::get_depth);
    let parent_agent_id_opt: Option<String> = limits
        .and_then(SubAgentTurnLimits::try_get_parent_agent_id)
        .map(str::to_string);
    let allowed_tools: &[String] = limits.map_or(&[], |l: &SubAgentTurnLimits| {
        l.get_allowed_tools().as_slice()
    });
    let max_steps: usize = limits.map_or(MAX_AGENT_TOOL_STEPS, |l: &SubAgentTurnLimits| {
        if l.get_max_tool_rounds() > 0 {
            l.get_max_tool_rounds()
                .clamp(MIN_MAX_TOOL_CALLS, MAX_MAX_TOOL_CALLS)
        } else {
            MAX_AGENT_TOOL_STEPS
        }
    });
    let token_budget: u32 = limits.map_or(0, SubAgentTurnLimits::get_token_budget);
    let (plugin_tools, custom_system_persona, client_control): (
        &[PluginToolSpec],
        Option<&str>,
        Option<&ClientControlHandler>,
    ) = control_context;
    let (charter, blackboard, role, occupancy_pct, compact_threshold_pct): (
        &mut TaskCharter,
        &CoordinationBlackboard,
        AgentCoordinationRole,
        u8,
        u8,
    ) = coord_context;
    let (cancel_flag, mut on_event, mut plugin_dispatch): (&AtomicBool, EventFn, PluginFn) =
        callbacks;
    profile.validate()?;
    let resolved_key: String = resolve_profile_api_key(profile);
    let client: HttpClient = build_llm_http_client(LLM_HTTP_TIMEOUT_SECS);
    let effective_window: u64 = effective_context_window(profile, 0).max(1);
    let archive_dir: Option<PathBuf> = engine
        .user_home()
        .map(|home: PathBuf| home.join(AGENT_CONFIG_DIR_NAME));
    let retrieval_enabled: bool = archive_dir.is_some();
    let (mut active_snapshot, mut snapshot_committed): (FrozenPromptSnapshot, bool) =
        match initial_snapshot {
            Some(snap) if !snap.get_is_pending_freeze() => (snap.clone(), true),
            other => {
                let target_epoch: u64 = other.map_or(1, |snap: &FrozenPromptSnapshot| {
                    snap.get_prompt_epoch().max(1)
                });
                let carried_tid: String = other
                    .map(|snap: &FrozenPromptSnapshot| snap.get_transcript_thread_id().clone())
                    .unwrap_or_default();
                let mut candidate: FrozenPromptSnapshot = build_frozen_prompt_snapshot(
                    engine,
                    plugin_tools,
                    custom_system_persona,
                    role,
                    (effective_window, target_epoch, true, current_llm_epoch_ms()),
                );
                let _: &mut FrozenPromptSnapshot = candidate.set_transcript_thread_id(carried_tid);
                (candidate, false)
            }
        };
    let share_parent_prefix_for_subagent: bool = limits.is_some()
        && initial_snapshot
            .is_some_and(|snap: &FrozenPromptSnapshot| !snap.get_is_pending_freeze());
    let catalog_fallback: &[Value] = if active_snapshot.get_frozen_catalog_schemas().is_empty() {
        active_snapshot.get_frozen_tool_schemas()
    } else {
        active_snapshot.get_frozen_catalog_schemas()
    };
    let mut all_tools: Vec<Value> = if !share_parent_prefix_for_subagent
        && (depth > 0 || !allowed_tools.is_empty())
    {
        let source_schemas: &[Value] = if depth > 0 {
            catalog_fallback
        } else {
            active_snapshot.get_frozen_tool_schemas()
        };
        filter_tools_by_subagent_limits(source_schemas, role, depth, allowed_tools, plugin_tools)
    } else {
        let mut tools: Vec<Value> = active_snapshot.get_frozen_tool_schemas().clone();
        if depth >= MAX_DELEGATION_DEPTH {
            tools.retain(|schema: &Value| {
                let name: &str = schema
                    .pointer(JPTR_FUNCTION_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                !matches!(
                    name,
                    HARNESS_TOOL_SPAWN_SUBAGENT | HARNESS_TOOL_FORK_SUBAGENT
                )
            });
        }
        if depth == 0 {
            tools.retain(|schema: &Value| {
                schema
                    .pointer(JPTR_FUNCTION_NAME)
                    .and_then(|v: &Value| v.as_str())
                    != Some(HARNESS_TOOL_SUBAGENT_REPORT)
            });
        } else {
            let report_allowed: bool = allowed_tools.is_empty()
                || allowed_tools
                    .iter()
                    .any(|allow: &String| allow.as_str() == HARNESS_TOOL_SUBAGENT_REPORT);
            let has_report: bool = tools.iter().any(|schema: &Value| {
                schema
                    .pointer(JPTR_FUNCTION_NAME)
                    .and_then(|v: &Value| v.as_str())
                    == Some(HARNESS_TOOL_SUBAGENT_REPORT)
            });
            if report_allowed
                && !has_report
                && let Some(rep_schema) = catalog_fallback.iter().find(|schema: &&Value| {
                    schema
                        .pointer(JPTR_FUNCTION_NAME)
                        .and_then(|v: &Value| v.as_str())
                        == Some(HARNESS_TOOL_SUBAGENT_REPORT)
                })
            {
                tools.push(rep_schema.clone());
            }
        }
        tools
    };
    let mut full_catalog_tools: Vec<Value> =
        if active_snapshot.get_frozen_catalog_schemas().is_empty() {
            all_tools.clone()
        } else {
            active_snapshot.get_frozen_catalog_schemas().clone()
        };
    let live_tool_names: HashSet<String> = collect_tool_name_set(
        &build_agent_tool_schemas_with_coordination(plugin_tools),
        plugin_tools,
    )
    .into_iter()
    .collect();
    let latest_prompt: String = history
        .iter()
        .rev()
        .find(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::User)
        .map(|m: &LlmChatMessage| m.get_content().clone())
        .unwrap_or_default();
    let _: bool = charter.init_goal_if_empty(&latest_prompt);
    let mut expanded_domains: Vec<ToolDomain> = default_expanded_tool_domains();
    let mut convo: Vec<LlmChatMessage> = Vec::with_capacity(history.len() + 8);
    let sys_msgs: Vec<LlmChatMessage> = compose_system_context_from_snapshot(&active_snapshot);
    convo.extend(sys_msgs);
    convo.extend(history.iter().cloned());
    let _: usize = attach_active_live_vision_frames_to_convo(engine, &mut convo, true);
    let harness_session_id: String = if active_snapshot.get_transcript_thread_id().is_empty() {
        DEFAULT_TRANSCRIPT_THREAD_ID.to_string()
    } else {
        active_snapshot.get_transcript_thread_id().clone()
    };
    let mut harness_log: SessionEventLog =
        SessionEventLog::from_llm_messages(harness_session_id, history, current_llm_epoch_ms());
    let ws_root_turn: PathBuf = engine.workspace_root();
    let mut instructions_engine: AgentInstructionsEngine = AgentInstructionsEngine::new(
        ws_root_turn.clone(),
        HARNESS_INSTRUCTIONS_DEFAULT_MAX_BYTES,
        engine.user_home(),
    );
    let _: Vec<LoadedInstructionFile> = instructions_engine.preload(&ws_root_turn);
    let mut subagent_report_captured: Option<SubagentReportPayload> = None;
    let parallel_plugin_dispatcher: Option<SharedPluginDispatcher> =
        engine.parallel_plugin_dispatcher();
    let mut model_request_count: u32 = 0;
    let mut retry_count: u32 = 0;
    let mut budget_tier: BudgetTier =
        evaluate_budget_tier_for_retrieval(occupancy_pct, compact_threshold_pct, retrieval_enabled);
    let mut metrics: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = metrics.set_budget_tier(budget_tier);
    let mut last_compacted_step: Option<usize> = None;
    let turn_start: Instant = Instant::now();
    let mut total_prompt: u32 = 0;
    let mut total_comp: u32 = 0;
    let mut last_prompt_tokens: u32 = 0;
    let mut last_completion_tokens: u32 = 0;
    let mut prev_step_prompt_tokens: u64 = 0;
    let mut saw_cache_telemetry: bool = false;
    let mut prev_wire_prefix: Option<(usize, u64)> = None;
    let mut wrapup_tools: Vec<Value> = Vec::new();
    let mut wrapup_tools_meta: (u64, u64) = (0, 0);
    let mut total_tools: usize = 0;
    let mut workspace_mutated: bool = false;
    let mut raw_spans: Vec<(String, f32, DynamicTone)> = Vec::new();
    let mut pending_approvals: Vec<LlmPendingApproval> = Vec::new();
    let mut suspended_convo: Vec<LlmChatMessage> = Vec::new();
    let mut call_records: Vec<AgentCallRecord> = Vec::new();
    let mut dynamic_blocks: Vec<DynamicUiBlock> = Vec::new();
    let mut final_text: String = String::new();
    let mut full_reasoning: String = String::new();
    let mut advisor: ToolFailureAdvisor = ToolFailureAdvisor::default();
    let mut charter_dirty: bool = false;
    let mut continuation_retries: usize = 0;
    let mut hit_step_limit: bool = false;
    for step_idx in 0..max_steps {
        if cancel_flag.load(Ordering::Acquire) {
            break;
        }
        if token_budget > 0
            && u64::from(total_prompt).saturating_add(u64::from(total_comp))
                >= u64::from(token_budget)
        {
            break;
        }
        let live_occ_pct: u8 =
            compute_live_occupancy_pct(&convo, last_prompt_tokens, effective_window);
        let effective_occ_pct: u8 = if last_compacted_step.is_some() {
            live_occ_pct
        } else {
            live_occ_pct.max(occupancy_pct)
        };
        budget_tier = evaluate_budget_tier_for_retrieval(
            effective_occ_pct,
            compact_threshold_pct,
            retrieval_enabled,
        );
        let _: &mut CoordinationMetrics = metrics.set_budget_tier(budget_tier);
        let is_hard_overflow: bool = effective_occ_pct >= COMPACT_HARD_OVERFLOW_PCT;
        let cooldown_steps: usize = if is_hard_overflow { 1 } else { 2 };
        let cooldown_ok: bool = last_compacted_step
            .is_none_or(|prev: usize| step_idx >= prev.saturating_add(cooldown_steps));
        if (budget_tier == BudgetTier::CompactRequired || is_hard_overflow)
            && convo.len() > 3
            && cooldown_ok
            && flush_inner_compaction_epoch(
                &mut harness_log,
                &mut convo,
                &mut all_tools,
                &mut active_snapshot,
                &mut snapshot_committed,
                (
                    charter,
                    &mut metrics,
                    profile.get_model_id().as_str(),
                    effective_window,
                    compact_threshold_pct,
                    is_hard_overflow,
                ),
                (engine, plugin_tools, custom_system_persona, role),
            )
        {
            let post_compact_catalog: &[Value] =
                if active_snapshot.get_frozen_catalog_schemas().is_empty() {
                    &all_tools
                } else {
                    active_snapshot.get_frozen_catalog_schemas()
                };
            if depth > 0 || !allowed_tools.is_empty() {
                let source_schemas: &[Value] = if depth > 0 {
                    post_compact_catalog
                } else {
                    &all_tools
                };
                all_tools = filter_tools_by_subagent_limits(
                    source_schemas,
                    role,
                    depth,
                    allowed_tools,
                    plugin_tools,
                );
            } else {
                all_tools.retain(|schema: &Value| {
                    schema
                        .pointer(JPTR_FUNCTION_NAME)
                        .and_then(|v: &Value| v.as_str())
                        != Some(HARNESS_TOOL_SUBAGENT_REPORT)
                });
            }
            full_catalog_tools = if active_snapshot.get_frozen_catalog_schemas().is_empty() {
                all_tools.clone()
            } else {
                active_snapshot.get_frozen_catalog_schemas().clone()
            };
            last_compacted_step = Some(step_idx);
            prev_step_prompt_tokens = 0;
            saw_cache_telemetry = false;
            prev_wire_prefix = None;
            on_event(LlmStreamEvent::CharterUpdated(charter.clone()));
        }
        let total_tool_count: usize = full_catalog_tools.len().max(all_tools.len());
        let saved_schema_tokens: u64 = if total_tool_count > all_tools.len() {
            let full_bytes: usize = full_catalog_tools
                .iter()
                .map(|s: &Value| to_string(s).map_or(0, |raw: String| raw.len()))
                .sum();
            let active_bytes: usize = all_tools
                .iter()
                .map(|s: &Value| to_string(s).map_or(0, |raw: String| raw.len()))
                .sum();
            (full_bytes.saturating_sub(active_bytes) / 4) as u64
        } else {
            0
        };
        let mut step_tools: Vec<Value> = all_tools.clone();
        let active_tools_meta: (u64, u64) = (
            active_snapshot.get_prompt_epoch(),
            active_snapshot.get_prefix_fingerprint(),
        );
        if wrapup_tools_meta != active_tools_meta {
            wrapup_tools = step_tools.clone();
            wrapup_tools_meta = active_tools_meta;
        }
        let schema_saved_next: u64 = metrics
            .get_schema_tokens_saved()
            .saturating_add(saved_schema_tokens);
        let _: &mut CoordinationMetrics = metrics
            .set_schema_tokens_saved(schema_saved_next)
            .set_active_tool_count(step_tools.len())
            .set_total_tool_count(total_tool_count);
        on_event(LlmStreamEvent::MetricsUpdated(metrics.clone()));
        let step_start: Instant = Instant::now();
        let mut step_emitted: bool = false;
        let mut step_reasoning_emitted: bool = false;
        let mut overflow_retries: usize = 0;
        let mut step_thread_scope: Option<String> = active_snapshot_thread_scope(&active_snapshot);
        let mut step_cache_key: String = derive_prompt_cache_key_for_epoch_and_thread(
            profile,
            &convo,
            active_snapshot.get_prompt_epoch(),
            active_snapshot.get_prefix_fingerprint(),
            step_thread_scope.as_deref().unwrap_or(""),
        );
        if let Some((prev_len, prev_hash)) = prev_wire_prefix
            && (convo.len() < prev_len
                || hash_step_prefix(&convo, &step_tools, &step_cache_key, prev_len) != prev_hash)
        {
            let next_local: u64 = metrics.get_cache_local_prefix_breaks().saturating_add(1);
            let _: &mut CoordinationMetrics = metrics.set_cache_local_prefix_breaks(next_local);
        }
        let mut cur_wire_prefix: (usize, u64) = (
            convo.len(),
            hash_step_prefix(&convo, &step_tools, &step_cache_key, convo.len()),
        );
        let step_resp: ProviderStepResponse = loop {
            let epoch_meta: Option<PromptEpochCacheKeyMeta> = Some((
                active_snapshot.get_prompt_epoch(),
                active_snapshot.get_prefix_fingerprint(),
            ));
            let (call_res, transient_retries): (Result<ProviderStepResponse, String>, u32) =
                call_provider_with_retry_dispatch_counted(
                    &client,
                    profile,
                    &resolved_key,
                    &convo,
                    &step_tools,
                    (true, cancel_flag, epoch_meta, step_thread_scope.as_deref()),
                    &mut |is_reasoning: bool, chunk: &str| {
                        if is_reasoning {
                            if !step_reasoning_emitted && !full_reasoning.is_empty() {
                                on_event(LlmStreamEvent::ReasoningDelta("\n\n".to_string()));
                            }
                            step_reasoning_emitted = true;
                            on_event(LlmStreamEvent::ReasoningDelta(chunk.to_string()));
                        } else {
                            if !step_emitted && step_idx > 0 && !final_text.is_empty() {
                                on_event(LlmStreamEvent::Delta("\n\n".to_string()));
                            }
                            step_emitted = true;
                            on_event(LlmStreamEvent::Delta(chunk.to_string()));
                        }
                    },
                );
            model_request_count =
                model_request_count.saturating_add(1u32.saturating_add(transient_retries));
            retry_count = retry_count.saturating_add(transient_retries);
            match call_res {
                Ok(resp) => {
                    if !snapshot_committed {
                        let _: &mut FrozenPromptSnapshot =
                            active_snapshot.set_is_pending_freeze(false);
                        snapshot_committed = true;
                        on_event(LlmStreamEvent::PromptEpochRefreshed(Box::new(
                            active_snapshot.clone(),
                        )));
                    }
                    break resp;
                }
                Err(err_msg)
                    if overflow_retries < COMPACT_MAX_OVERFLOW_RETRIES
                        && !cancel_flag.load(Ordering::Acquire)
                        && is_context_overflow_error(&err_msg) =>
                {
                    overflow_retries = overflow_retries.saturating_add(1);
                    retry_count = retry_count.saturating_add(1);
                    let _: bool = flush_inner_compaction_epoch(
                        &mut harness_log,
                        &mut convo,
                        &mut all_tools,
                        &mut active_snapshot,
                        &mut snapshot_committed,
                        (
                            charter,
                            &mut metrics,
                            profile.get_model_id().as_str(),
                            effective_window,
                            compact_threshold_pct,
                            true,
                        ),
                        (engine, plugin_tools, custom_system_persona, role),
                    );
                    if depth > 0 || !allowed_tools.is_empty() {
                        all_tools = filter_tools_by_subagent_limits(
                            &all_tools,
                            role,
                            depth,
                            allowed_tools,
                            plugin_tools,
                        );
                    }
                    full_catalog_tools = if active_snapshot.get_frozen_catalog_schemas().is_empty()
                    {
                        all_tools.clone()
                    } else {
                        active_snapshot.get_frozen_catalog_schemas().clone()
                    };
                    step_tools = all_tools.clone();
                    wrapup_tools = step_tools.clone();
                    wrapup_tools_meta = (
                        active_snapshot.get_prompt_epoch(),
                        active_snapshot.get_prefix_fingerprint(),
                    );
                    prev_step_prompt_tokens = 0;
                    saw_cache_telemetry = false;
                    step_thread_scope = active_snapshot_thread_scope(&active_snapshot);
                    step_cache_key = derive_prompt_cache_key_for_epoch_and_thread(
                        profile,
                        &convo,
                        active_snapshot.get_prompt_epoch(),
                        active_snapshot.get_prefix_fingerprint(),
                        step_thread_scope.as_deref().unwrap_or(""),
                    );
                    cur_wire_prefix = (
                        convo.len(),
                        hash_step_prefix(&convo, &step_tools, &step_cache_key, convo.len()),
                    );
                    last_compacted_step = Some(step_idx);
                    budget_tier = BudgetTier::CompactRequired;
                    let _: &mut CoordinationMetrics = metrics.set_budget_tier(budget_tier);
                    on_event(LlmStreamEvent::CharterUpdated(charter.clone()));
                    on_event(LlmStreamEvent::MetricsUpdated(metrics.clone()));
                }
                Err(err_msg) => {
                    if total_tools > 0 || !final_text.trim().is_empty() {
                        let cp_convo: Vec<LlmChatMessage> = convo
                            .iter()
                            .filter(|msg: &&LlmChatMessage| {
                                msg.get_role() != LlmMessageRole::System
                            })
                            .cloned()
                            .collect();
                        if !cp_convo.is_empty() {
                            on_event(LlmStreamEvent::TurnCheckpoint(cp_convo));
                        }
                    }
                    return Err(err_msg);
                }
            }
        };
        if !step_resp.get_reasoning_text().is_empty() {
            if !step_reasoning_emitted {
                if !full_reasoning.is_empty() {
                    on_event(LlmStreamEvent::ReasoningDelta("\n\n".to_string()));
                }
                on_event(LlmStreamEvent::ReasoningDelta(
                    step_resp.get_reasoning_text().clone(),
                ));
            }
            if !full_reasoning.is_empty() {
                full_reasoning.push_str("\n\n");
            }
            full_reasoning.push_str(step_resp.get_reasoning_text());
        }
        let mut text: String = step_resp.get_text().clone();
        let mut calls: Vec<LlmToolCall> = step_resp.get_tool_calls().clone();
        let p_tok: u32 = step_resp.get_prompt_tokens();
        let c_tok: u32 = step_resp.get_completion_tokens();
        if p_tok > 0 {
            last_prompt_tokens = p_tok;
            last_completion_tokens = c_tok;
        }
        let was_truncated: bool = step_resp.get_was_truncated();
        let step_ms: f32 = step_start.elapsed().as_secs_f32() * 1000.0;
        total_prompt = total_prompt.saturating_add(p_tok);
        total_comp = total_comp.saturating_add(c_tok);
        let next_cache_read: u64 = metrics
            .get_cache_read_tokens()
            .saturating_add(step_resp.get_cache_read_tokens());
        let next_cache_create: u64 = metrics
            .get_cache_creation_tokens()
            .saturating_add(step_resp.get_cache_creation_tokens());
        let next_total_prompt: u64 = metrics
            .get_total_prompt_tokens()
            .saturating_add(u64::from(p_tok));
        let _: &mut CoordinationMetrics = metrics
            .set_cache_read_tokens(next_cache_read)
            .set_cache_creation_tokens(next_cache_create)
            .set_total_prompt_tokens(next_total_prompt);
        record_step_cache_prefix_telemetry(
            &mut metrics,
            u64::from(p_tok),
            step_resp.get_cache_read_tokens(),
            step_resp.get_cache_creation_tokens(),
            &mut prev_step_prompt_tokens,
            &mut saw_cache_telemetry,
        );
        prev_wire_prefix = Some(cur_wire_prefix);
        on_event(LlmStreamEvent::MetricsUpdated(metrics.clone()));
        raw_spans.push((
            format!("llm.step.{} ({})", step_idx + 1, profile.get_model_id()),
            step_ms,
            DynamicTone::Primary,
        ));
        if calls.is_empty() && !text.is_empty() && !cancel_flag.load(Ordering::Acquire) {
            let (cleaned_text, inline_calls): (String, Vec<LlmToolCall>) =
                extract_inline_tool_calls_from_text(&text);
            if !inline_calls.is_empty() {
                text = cleaned_text;
                calls = inline_calls;
            }
        }
        if !step_emitted && !text.is_empty() && !cancel_flag.load(Ordering::Acquire) {
            if step_idx > 0 && !final_text.is_empty() {
                on_event(LlmStreamEvent::Delta("\n\n".to_string()));
            }
            on_event(LlmStreamEvent::Delta(text.clone()));
        }
        if calls.is_empty() || cancel_flag.load(Ordering::Acquire) {
            if !cancel_flag.load(Ordering::Acquire)
                && continuation_retries < MAX_PREMATURE_STOP_RETRIES
                && step_idx + 1 < max_steps
            {
                let is_empty_reply: bool = text.trim().is_empty();
                let is_thinking_only: bool = is_empty_reply
                    && (step_resp.get_had_reasoning()
                        || !step_resp.get_reasoning_text().is_empty());
                let is_premature_narration: bool =
                    looks_like_premature_plan_narration(&text, total_tools, charter);
                let mut should_continue: bool = is_empty_reply || was_truncated;
                if is_premature_narration {
                    should_continue = true;
                }
                if should_continue {
                    continuation_retries = continuation_retries.saturating_add(1);
                    if !text.trim().is_empty() {
                        if !final_text.is_empty() {
                            final_text.push_str("\n\n");
                        }
                        final_text.push_str(&text);
                    }
                    let nudge: &str = if was_truncated {
                        MSG_CONTINUE_TRUNCATED_PROMPT
                    } else if is_thinking_only {
                        MSG_CONTINUE_THINKING_ONLY_PROMPT
                    } else if is_empty_reply {
                        MSG_CONTINUE_EMPTY_PROMPT
                    } else {
                        MSG_CONTINUE_PREMATURE_PROMPT
                    };
                    append_continuation_nudge(
                        &mut convo,
                        &text,
                        step_resp.get_reasoning_text(),
                        step_resp.get_thinking_blocks(),
                        nudge,
                    );
                    continue;
                }
            }
            if !final_text.is_empty() && !text.is_empty() && step_idx > 0 {
                final_text.push_str("\n\n");
                final_text.push_str(&text);
            } else if !text.is_empty() {
                final_text = text;
            }
            break;
        }
        normalize_tool_call_ids(&mut calls, step_idx);
        if !text.is_empty() {
            if !final_text.is_empty() {
                final_text.push_str("\n\n");
            }
            final_text.push_str(&text);
        }
        let mut assistant_msg: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Assistant, text.clone());
        assistant_msg.set_tool_calls(calls.clone());
        if !step_resp.get_reasoning_text().is_empty() {
            assistant_msg.set_reasoning_content(step_resp.get_reasoning_text().clone());
        }
        if !step_resp.get_thinking_blocks().is_empty() {
            assistant_msg.set_thinking_blocks(step_resp.get_thinking_blocks().clone());
        }
        let _: Option<u64> = harness_log.append_llm_message(current_llm_epoch_ms(), &assistant_msg);
        convo.push(assistant_msg);
        let mut step_paused_for_approval: bool = false;
        let mut step_vision_attachments: Vec<LlmMediaAttachment> = Vec::new();
        let mut step_instruction_deltas: Vec<InstructionDelta> = Vec::new();
        let transcript_tid: String = if active_snapshot.get_transcript_thread_id().is_empty() {
            DEFAULT_TRANSCRIPT_THREAD_ID.to_string()
        } else {
            active_snapshot.get_transcript_thread_id().clone()
        };
        let mut preflights: Vec<PreFlightValidationResult> = Vec::with_capacity(calls.len());
        let mut active_records: Vec<AgentCallRecord> = Vec::with_capacity(calls.len());
        let mut descriptors: Vec<ToolCallDescriptor> = Vec::with_capacity(calls.len());
        let has_parallel_plugin: bool = parallel_plugin_dispatcher.is_some();
        let plugin_tool_index: HashMap<&str, &PluginToolSpec> =
            ToolExecutionScheduler::build_plugin_index(plugin_tools);
        for (idx, call) in calls.iter().enumerate() {
            on_event(LlmStreamEvent::ToolStarted(call.get_name().clone()));
            let preflight: PreFlightValidationResult =
                preflight_validate_tool_call(engine, call.get_name(), call.get_arguments_json());
            let attempted_next: u64 = metrics.get_tool_calls_attempted().saturating_add(1);
            let _: &mut CoordinationMetrics = metrics.set_tool_calls_attempted(attempted_next);
            if preflight.get_was_repaired() {
                let rep_next: u64 = metrics.get_tool_calls_repaired().saturating_add(1);
                let _: &mut CoordinationMetrics = metrics.set_tool_calls_repaired(rep_next);
            }
            let normalized_args: String = preflight.get_normalized_json().clone();
            let (call_category, call_source, call_display_name): (
                AgentCallCategory,
                String,
                String,
            ) = classify_agent_call(call.get_name(), &normalized_args, plugin_tools);
            let record_id: String = if call.get_call_id().trim().is_empty() {
                format!("call-{}-{}", step_idx + 1, call_records.len() + idx + 1)
            } else {
                call.get_call_id().clone()
            };
            let started_at: String = format_runtime_local_timestamp(CALL_TRACE_TIME_FORMAT);
            let mut active_record: AgentCallRecord = AgentCallRecord::new(
                record_id,
                call_category,
                call_source,
                call_display_name,
                normalized_args.clone(),
                AgentCallStatus::Running,
            );
            active_record.set_timestamp(started_at);
            on_event(LlmStreamEvent::CallStarted(active_record.clone()));
            if (call.get_name().as_str() == HARNESS_TOOL_SPAWN_SUBAGENT
                || call.get_name().as_str() == HARNESS_TOOL_FORK_SUBAGENT)
                && depth < MAX_DELEGATION_DEPTH
            {
                let start_prompt: String = preflight
                    .get_repaired_args()
                    .get(JKEY_TASK)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !start_prompt.is_empty() {
                    let is_fork: bool = call.get_name().as_str() == HARNESS_TOOL_FORK_SUBAGENT;
                    let sub_id: String = match parent_agent_id_opt.as_deref() {
                        Some(parent_aid) if !parent_aid.trim().is_empty() => {
                            format!("{parent_aid}/s{}-{}", step_idx + 1, idx + 1)
                        }
                        _ => format!("subagent-{}-{}", step_idx + 1, idx + 1),
                    };
                    let sub_role: &str = if is_fork {
                        HARNESS_SUBAGENT_ROLE_FORK
                    } else {
                        HARNESS_SUBAGENT_ROLE_SPAWN
                    };
                    let mut start_ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
                        sub_id.clone(),
                        sub_id,
                        sub_role.to_string(),
                        start_prompt,
                        depth.saturating_add(1),
                    );
                    let _: &mut SubagentLifecycleEvent =
                        start_ev.set_parent_agent_id(parent_agent_id_opt.clone());
                    on_event(LlmStreamEvent::SubagentStarted(start_ev));
                }
            }
            let mut desc: ToolCallDescriptor = ToolExecutionScheduler::classify_call_indexed(
                idx,
                call.get_call_id(),
                call.get_name(),
                &normalized_args,
                &plugin_tool_index,
                has_parallel_plugin,
            );
            if matches!(
                call.get_name().as_str(),
                HARNESS_TOOL_SPAWN_SUBAGENT | HARNESS_TOOL_FORK_SUBAGENT
            ) {
                let _: &mut ToolCallDescriptor = desc.set_worker_thread_safe(false);
            }
            descriptors.push(desc);
            active_records.push(active_record);
            preflights.push(preflight);
        }
        let sched_cfg: ToolScheduleConfig = ToolScheduleConfig::default();
        let plan: ToolExecutionPlan = ToolExecutionScheduler::plan_batch(
            descriptors.clone(),
            sched_cfg,
        )
        .unwrap_or_else(|_| {
            ToolExecutionScheduler::plan_batch(descriptors, ToolScheduleConfig::new(1, 1, false))
                .unwrap_or_else(|_| ToolExecutionPlan::new(Vec::new(), Vec::new(), 0, 0))
        });
        let harness_log_snapshot: SessionEventLog = harness_log.clone();
        type StepCallExecOut = (
            String,
            bool,
            Option<LlmPendingApproval>,
            f32,
            Option<(String, SubagentMode, SubagentReportPayload)>,
        );
        let caller_tid_for_plugins: Option<String> =
            if transcript_tid == DEFAULT_TRANSCRIPT_THREAD_ID || transcript_tid.trim().is_empty() {
                None
            } else {
                Some(transcript_tid.clone())
            };
        let (batch_outputs, sched_stats): (Vec<Option<StepCallExecOut>>, ToolScheduleStats) =
            ToolExecutionScheduler::execute_dag(
                &plan,
                sched_cfg,
                cancel_flag,
                |idx: usize| -> (StepCallExecOut, u64, bool) {
                    let tool_start: Instant = Instant::now();
                    let call: &LlmToolCall = &calls[idx];
                    let preflight: &PreFlightValidationResult = &preflights[idx];
                    let normalized_args: &String = preflight.get_normalized_json();
                    let tool_not_in_allowlist: bool = !allowed_tools.is_empty()
                        && !allowed_tools
                            .iter()
                            .any(|allow: &String| allow.as_str() == call.get_name().as_str());
                    let tool_denied_by_subagent_domain: bool =
                        (call.get_name().as_str() == HARNESS_TOOL_SUBAGENT_REPORT && depth == 0)
                            || (depth >= MAX_DELEGATION_DEPTH
                                && matches!(
                                    call.get_name().as_str(),
                                    HARNESS_TOOL_SPAWN_SUBAGENT | HARNESS_TOOL_FORK_SUBAGENT
                                ))
                            || (share_parent_prefix_for_subagent
                                && !is_domain_authorized_for_role_at_depth(
                                    role,
                                    classify_tool_domain(call.get_name(), plugin_tools),
                                    depth,
                                ));
                    let subagent_rep: Option<(String, SubagentMode, SubagentReportPayload)> = None;
                    let (raw_tool_json, mutated, maybe_approval): (
                        String,
                        bool,
                        Option<LlmPendingApproval>,
                    ) = if tool_not_in_allowlist || tool_denied_by_subagent_domain {
                        (
                            format_tool_error_with_hint(
                                call.get_name(),
                                ERR_CODE_TOOL_NOT_ALLOWED,
                                ERR_CODE_TOOL_NOT_ALLOWED,
                                HINT_TOOL_NOT_ALLOWED,
                            ),
                            false,
                            None,
                        )
                    } else if call.get_name().as_str() == TOOL_TOOL_SEARCH {
                        let out_json: String = execute_tool_search_tool(
                            &full_catalog_tools,
                            role,
                            depth,
                            preflight.get_repaired_args(),
                            plugin_tools,
                        );
                        (out_json, false, None)
                    } else if call.get_name().as_str() == TOOL_TRANSCRIPT_SEARCH {
                        let out_json: String = execute_transcript_search_tool(
                            archive_dir.as_deref(),
                            &transcript_tid,
                            preflight.get_repaired_args(),
                        );
                        (out_json, false, None)
                    } else if call.get_name().as_str() == TOOL_TRANSCRIPT_READ {
                        let out_json: String = execute_transcript_read_tool(
                            archive_dir.as_deref(),
                            &transcript_tid,
                            preflight.get_repaired_args(),
                        );
                        (out_json, false, None)
                    } else if call.get_name().as_str() == TOOL_MCP_INVOKE {
                        match prepare_mcp_invoke_call(
                            &full_catalog_tools,
                            Some(&live_tool_names),
                            role,
                            depth,
                            preflight.get_repaired_args(),
                            plugin_tools,
                        ) {
                            Ok(prep) => {
                                if !allowed_tools.is_empty()
                                    && !allowed_tools.iter().any(|allow: &String| {
                                        allow.as_str() == prep.get_tool_name().as_str()
                                    })
                                {
                                    (
                                        format_tool_error_with_hint(
                                            prep.get_tool_name(),
                                            ERR_CODE_TOOL_NOT_ALLOWED,
                                            ERR_CODE_TOOL_NOT_ALLOWED,
                                            HINT_TOOL_NOT_ALLOWED,
                                        ),
                                        false,
                                        None,
                                    )
                                } else {
                                    let mut invoked_call: LlmToolCall = LlmToolCall::new(
                                        call.get_call_id().clone(),
                                        prep.get_tool_name().clone(),
                                        prep.get_arguments_json().clone(),
                                    );
                                    if !call.get_thought_signature().is_empty() {
                                        invoked_call.set_thought_signature(
                                            call.get_thought_signature().clone(),
                                        );
                                    }
                                    let (raw_out, was_mut, apr): (
                                        String,
                                        bool,
                                        Option<LlmPendingApproval>,
                                    ) = execute_agent_tool_call_with_client_control(
                                        engine,
                                        &invoked_call,
                                        &mut |req: &PluginToolCallRequest| {
                                            let mut scoped_req: PluginToolCallRequest = req.clone();
                                            if scoped_req.try_get_caller_thread_id().is_none() {
                                                let _: &mut PluginToolCallRequest = scoped_req
                                                    .set_caller_thread_id(
                                                        caller_tid_for_plugins.clone(),
                                                    );
                                            }
                                            parallel_plugin_dispatcher.as_ref().and_then(
                                                |disp: &SharedPluginDispatcher| disp(&scoped_req),
                                            )
                                        },
                                        client_control,
                                    );
                                    if active_snapshot
                                        .get_frozen_tool_names()
                                        .contains(prep.get_tool_name())
                                        && raw_out.contains(HINT_UNKNOWN_TOOL)
                                    {
                                        (
                                            format_tool_unavailable_pending_compact(
                                                prep.get_tool_name(),
                                                prep.get_server_name(),
                                            ),
                                            false,
                                            None,
                                        )
                                    } else {
                                        (raw_out, was_mut, apr)
                                    }
                                }
                            }
                            Err(err_json) => (err_json, false, None),
                        }
                    } else if let Some(val_err) = preflight.try_get_validation_error() {
                        (
                            format_tool_error_with_hint(
                                call.get_name(),
                                RPC_ERR_BAD_REQUEST,
                                val_err,
                                HINT_RUNTIME_RPC_ERROR,
                            ),
                            false,
                            None,
                        )
                    } else {
                        let mut normalized_call: LlmToolCall = LlmToolCall::new(
                            call.get_call_id().clone(),
                            call.get_name().clone(),
                            normalized_args.clone(),
                        );
                        if !call.get_thought_signature().is_empty() {
                            normalized_call
                                .set_thought_signature(call.get_thought_signature().clone());
                        }
                        let (raw_out, was_mut, apr): (String, bool, Option<LlmPendingApproval>) =
                            execute_agent_tool_call_with_client_control(
                                engine,
                                &normalized_call,
                                &mut |req: &PluginToolCallRequest| {
                                    let mut scoped_req: PluginToolCallRequest = req.clone();
                                    if scoped_req.try_get_caller_thread_id().is_none() {
                                        let _: &mut PluginToolCallRequest = scoped_req
                                            .set_caller_thread_id(caller_tid_for_plugins.clone());
                                    }
                                    parallel_plugin_dispatcher
                                        .as_ref()
                                        .and_then(|disp: &SharedPluginDispatcher| disp(&scoped_req))
                                },
                                client_control,
                            );
                        if active_snapshot
                            .get_frozen_tool_names()
                            .contains(call.get_name())
                            && raw_out.contains(HINT_UNKNOWN_TOOL)
                        {
                            (
                                format_tool_unavailable_pending_compact(call.get_name(), ""),
                                false,
                                None,
                            )
                        } else {
                            (raw_out, was_mut, apr)
                        }
                    };
                    let tool_ms: f32 = tool_start.elapsed().as_secs_f32() * 1000.0;
                    let tool_dur_ms: u64 = tool_start.elapsed().as_millis() as u64;
                    let halt_now: bool = maybe_approval.is_some();
                    (
                        (
                            raw_tool_json,
                            mutated,
                            maybe_approval,
                            tool_ms,
                            subagent_rep,
                        ),
                        tool_dur_ms,
                        halt_now,
                    )
                },
                |idx: usize| -> (StepCallExecOut, u64, bool) {
                    let tool_start: Instant = Instant::now();
                    let call: &LlmToolCall = &calls[idx];
                    let preflight: &PreFlightValidationResult = &preflights[idx];
                    let normalized_args: &String = preflight.get_normalized_json();
                    let tool_not_in_allowlist: bool = !allowed_tools.is_empty()
                        && !allowed_tools
                            .iter()
                            .any(|allow: &String| allow.as_str() == call.get_name().as_str());
                    let tool_denied_by_subagent_domain: bool =
                        (call.get_name().as_str() == HARNESS_TOOL_SUBAGENT_REPORT && depth == 0)
                            || (share_parent_prefix_for_subagent
                                && !is_domain_authorized_for_role_at_depth(
                                    role,
                                    classify_tool_domain(call.get_name(), plugin_tools),
                                    depth,
                                ));
                    let mut subagent_rep: Option<(String, SubagentMode, SubagentReportPayload)> =
                        None;
                    let (raw_tool_json, mutated, maybe_approval): (
                        String,
                        bool,
                        Option<LlmPendingApproval>,
                    ) = if tool_not_in_allowlist || tool_denied_by_subagent_domain {
                        (
                            format_tool_error_with_hint(
                                call.get_name(),
                                ERR_CODE_TOOL_NOT_ALLOWED,
                                ERR_CODE_TOOL_NOT_ALLOWED,
                                HINT_TOOL_NOT_ALLOWED,
                            ),
                            false,
                            None,
                        )
                    } else if call.get_name().as_str() == HARNESS_TOOL_SPAWN_SUBAGENT
                        || call.get_name().as_str() == HARNESS_TOOL_FORK_SUBAGENT
                    {
                        let mode: SubagentMode =
                            if call.get_name().as_str() == HARNESS_TOOL_FORK_SUBAGENT {
                                SubagentMode::Fork
                            } else {
                                SubagentMode::Spawn
                            };
                        if depth >= MAX_DELEGATION_DEPTH {
                            (
                                format_tool_error_with_hint(
                                    call.get_name(),
                                    ERR_CODE_TOOL_NOT_ALLOWED,
                                    ERR_HARNESS_SUBAGENT_MAX_DEPTH,
                                    HINT_TOOL_NOT_ALLOWED,
                                ),
                                false,
                                None,
                            )
                        } else {
                            let task_prompt: String = preflight
                                .get_repaired_args()
                                .get(JKEY_TASK)
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            if task_prompt.is_empty() {
                                (
                                    format_tool_error_with_hint(
                                        call.get_name(),
                                        RPC_ERR_BAD_REQUEST,
                                        ERR_HARNESS_SUBAGENT_EMPTY_TASK,
                                        HINT_RUNTIME_RPC_ERROR,
                                    ),
                                    false,
                                    None,
                                )
                            } else {
                                let req_rounds: usize = preflight
                                    .get_repaired_args()
                                    .get(JKEY_MAX_ROUNDS)
                                    .and_then(Value::as_u64)
                                    .map_or(HARNESS_SUBAGENT_DEFAULT_ROUNDS, |v: u64| v as usize)
                                    .clamp(1, HARNESS_SUBAGENT_MAX_ROUNDS);
                                let child_history: Vec<LlmChatMessage> =
                                    SubagentIsolationEngine::prepare_initial_history(
                                        mode,
                                        &harness_log_snapshot,
                                        &task_prompt,
                                    );
                                let agent_id: String = match parent_agent_id_opt.as_deref() {
                                    Some(parent_aid) if !parent_aid.trim().is_empty() => {
                                        format!("{parent_aid}/s{}-{}", step_idx + 1, idx + 1)
                                    }
                                    _ => format!("subagent-{}-{}", step_idx + 1, idx + 1),
                                };
                                let sub_role: &str = if mode == SubagentMode::Fork {
                                    HARNESS_SUBAGENT_ROLE_FORK
                                } else {
                                    HARNESS_SUBAGENT_ROLE_SPAWN
                                };
                                let mut child_limits: SubAgentTurnLimits = SubAgentTurnLimits::new(
                                    Vec::new(),
                                    req_rounds,
                                    0,
                                    depth.saturating_add(1),
                                );
                                let _: &mut SubAgentTurnLimits =
                                    child_limits.set_parent_agent_id(Some(agent_id.clone()));
                                let shared_snap: Option<&FrozenPromptSnapshot> = match mode {
                                    SubagentMode::Fork => Some(&active_snapshot),
                                    SubagentMode::Spawn => None,
                                };
                                let child_role: AgentCoordinationRole =
                                    if role == AgentCoordinationRole::Coordinator {
                                        if engine.device_info().get_permission_mode()
                                            == PermissionMode::PlanReadOnly
                                        {
                                            AgentCoordinationRole::PlanReadOnly
                                        } else {
                                            AgentCoordinationRole::Builder
                                        }
                                    } else {
                                        role
                                    };
                                let child_outcome: Result<LlmAgentTurnResult, String> = {
                                    let child_plugin_cb: &mut dyn FnMut(
                                        &PluginToolCallRequest,
                                    ) -> Option<PluginToolCallResult> =
                                        &mut |req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                                            let mut scoped_req: PluginToolCallRequest = req.clone();
                                            if scoped_req.try_get_caller_thread_id().is_none() {
                                                let _: &mut PluginToolCallRequest = scoped_req
                                                    .set_caller_thread_id(
                                                        caller_tid_for_plugins.clone(),
                                                    );
                                            }
                                            if let Some(disp) = parallel_plugin_dispatcher.as_ref()
                                                && let Some(res) = disp(&scoped_req)
                                            {
                                                return Some(res);
                                            }
                                            plugin_dispatch(&scoped_req)
                                        };
                                    execute_harness_subagent_turn(
                                        engine,
                                        profile,
                                        &child_history,
                                        (plugin_tools, custom_system_persona, client_control),
                                        (blackboard, child_role, shared_snap, child_limits),
                                        (cancel_flag, &agent_id),
                                        (&mut on_event, child_plugin_cb),
                                    )
                                };
                                match child_outcome {
                                    Ok(child_res) => {
                                        let full_md: String =
                                            child_res.get_assistant_markdown().clone();
                                        let summary: String = full_md.trim().to_string();
                                        let clean_summary: String = if summary.is_empty() {
                                            HARNESS_SUBAGENT_EMPTY_SUMMARY.to_string()
                                        } else {
                                            summary
                                        };
                                        let child_approval: Option<LlmPendingApproval> =
                                            child_res.get_pending_approvals().first().cloned();
                                        let mut fin_ev: SubagentLifecycleEvent =
                                            SubagentLifecycleEvent::new(
                                                agent_id.clone(),
                                                agent_id.clone(),
                                                sub_role.to_string(),
                                                task_prompt.clone(),
                                                depth.saturating_add(1),
                                            );
                                        fin_ev.apply_turn_result(&child_res);
                                        let _: &mut SubagentLifecycleEvent = fin_ev
                                            .set_parent_agent_id(parent_agent_id_opt.clone())
                                            .set_succeeded(child_approval.is_none())
                                            .set_output_markdown(clean_summary.clone());
                                        if fin_ev.get_full_output_markdown().is_empty() {
                                            let _: &mut SubagentLifecycleEvent = fin_ev
                                                .set_full_output_markdown(clean_summary.clone());
                                        }
                                        on_event(LlmStreamEvent::SubagentFinished(fin_ev));
                                        let payload: SubagentReportPayload =
                                            SubagentReportPayload::new(
                                                SubagentReportStatus::Completed,
                                                clean_summary.clone(),
                                                Vec::new(),
                                            );
                                        subagent_rep = Some((agent_id.clone(), mode, payload));
                                        let out_val: Value = json_obj(vec![
                                            (JKEY_OK, Value::Bool(true)),
                                            (HARNESS_SUBAGENT_JKEY_AGENT_ID, jstr(&agent_id)),
                                            (
                                                HARNESS_SUBAGENT_JKEY_MODE,
                                                jstr(if mode == SubagentMode::Fork {
                                                    HARNESS_SUBAGENT_MODE_FORK
                                                } else {
                                                    HARNESS_SUBAGENT_MODE_SPAWN
                                                }),
                                            ),
                                            (
                                                HARNESS_JKEY_STATUS,
                                                jstr(HARNESS_SUBAGENT_STATUS_COMPLETED),
                                            ),
                                            (HARNESS_JKEY_SUMMARY, jstr(&clean_summary)),
                                        ]);
                                        (
                                            to_string(&out_val)
                                                .unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string()),
                                            child_res.get_workspace_mutated(),
                                            child_approval,
                                        )
                                    }
                                    Err(err_msg) => {
                                        let mut fin_ev: SubagentLifecycleEvent =
                                            SubagentLifecycleEvent::new(
                                                agent_id.clone(),
                                                agent_id,
                                                sub_role.to_string(),
                                                task_prompt.clone(),
                                                depth.saturating_add(1),
                                            );
                                        let _: &mut SubagentLifecycleEvent =
                                            fin_ev
                                                .set_parent_agent_id(parent_agent_id_opt.clone())
                                                .set_succeeded(false)
                                                .set_output_markdown(err_msg.clone())
                                                .set_full_output_markdown(err_msg.clone())
                                                .set_elapsed_ms(
                                                    tool_start.elapsed().as_millis() as u64
                                                );
                                        on_event(LlmStreamEvent::SubagentFinished(fin_ev));
                                        (
                                            format_tool_error_with_hint(
                                                call.get_name(),
                                                RPC_ERR_EXECUTION_FAILED,
                                                &err_msg,
                                                HINT_RUNTIME_RPC_ERROR,
                                            ),
                                            false,
                                            None,
                                        )
                                    }
                                }
                            }
                        }
                    } else if call.get_name().as_str() == HARNESS_TOOL_TODO_WRITE {
                        match TodoWriteEngine::execute_json(
                            &mut harness_log,
                            normalized_args,
                            TodoWriteConfig::new(false),
                            current_llm_epoch_ms(),
                        ) {
                            Ok(receipt) => (receipt, false, None),
                            Err(err_msg) => (
                                format_tool_error_with_hint(
                                    HARNESS_TOOL_TODO_WRITE,
                                    RPC_ERR_BAD_REQUEST,
                                    &err_msg,
                                    HINT_RUNTIME_RPC_ERROR,
                                ),
                                false,
                                None,
                            ),
                        }
                    } else if call.get_name().as_str() == HARNESS_TOOL_SUBAGENT_REPORT {
                        let mut temp_log: SessionEventLog =
                            SessionEventLog::new(transcript_tid.clone());
                        let rep_mode: SubagentMode = if share_parent_prefix_for_subagent {
                            SubagentMode::Fork
                        } else {
                            SubagentMode::Spawn
                        };
                        match SubagentIsolationEngine::record_report(
                            &mut temp_log,
                            &format!("child-d{depth}"),
                            rep_mode,
                            normalized_args,
                            current_llm_epoch_ms(),
                        ) {
                            Ok(payload) => {
                                subagent_report_captured = Some(payload.clone());
                                subagent_rep = Some((format!("child-d{depth}"), rep_mode, payload));
                                ("{\"ok\":true,\"recorded\":true}".to_string(), false, None)
                            }
                            Err(err_msg) => (
                                format_tool_error_with_hint(
                                    HARNESS_TOOL_SUBAGENT_REPORT,
                                    RPC_ERR_BAD_REQUEST,
                                    &err_msg,
                                    HINT_RUNTIME_RPC_ERROR,
                                ),
                                false,
                                None,
                            ),
                        }
                    } else if call.get_name().as_str() == TOOL_UPDATE_TASK_CHARTER {
                        let out_json: String = execute_update_task_charter_tool(
                            charter,
                            Some(blackboard),
                            preflight.get_repaired_args(),
                            DEFAULT_COORD_ACTOR,
                        );
                        charter_dirty = true;
                        on_event(LlmStreamEvent::CharterUpdated(charter.clone()));
                        (out_json, false, None)
                    } else if call.get_name().as_str() == TOOL_EXPAND_TOOLSET {
                        let out_json: String = execute_expand_toolset_tool_at_depth(
                            role,
                            depth,
                            preflight.get_repaired_args(),
                            &mut expanded_domains,
                        );
                        (out_json, false, None)
                    } else if call.get_name().as_str() == TOOL_RENDER_EUV_UI {
                        match execute_render_euv_ui_tool(preflight.get_repaired_args()) {
                            Ok((block, receipt)) => {
                                register_dynamic_ui_block_in_engine(engine, &block);
                                on_event(LlmStreamEvent::DynamicUiMounted(block.clone()));
                                dynamic_blocks.push(block);
                                (receipt, false, None)
                            }
                            Err(err_msg) => (
                                format_tool_error_with_hint(
                                    TOOL_RENDER_EUV_UI,
                                    RPC_ERR_BAD_REQUEST,
                                    &err_msg,
                                    HINT_RENDER_EUV_UI,
                                ),
                                false,
                                None,
                            ),
                        }
                    } else if is_vision_tool_name(call.get_name()) {
                        let outcome: VisionToolExecutionOutcome = engine
                            .execute_vision_tool(call.get_name(), preflight.get_repaired_args());
                        if let Some(att) = outcome.try_get_attachment().clone() {
                            step_vision_attachments.push(att);
                        }
                        (outcome.get_json_output().clone(), false, None)
                    } else if call.get_name().as_str() == TOOL_MCP_INVOKE {
                        match prepare_mcp_invoke_call(
                            &full_catalog_tools,
                            Some(&live_tool_names),
                            role,
                            depth,
                            preflight.get_repaired_args(),
                            plugin_tools,
                        ) {
                            Ok(prep) => {
                                if !allowed_tools.is_empty()
                                    && !allowed_tools.iter().any(|allow: &String| {
                                        allow.as_str() == prep.get_tool_name().as_str()
                                    })
                                {
                                    (
                                        format_tool_error_with_hint(
                                            prep.get_tool_name(),
                                            ERR_CODE_TOOL_NOT_ALLOWED,
                                            ERR_CODE_TOOL_NOT_ALLOWED,
                                            HINT_TOOL_NOT_ALLOWED,
                                        ),
                                        false,
                                        None,
                                    )
                                } else {
                                    let mut invoked_call: LlmToolCall = LlmToolCall::new(
                                        call.get_call_id().clone(),
                                        prep.get_tool_name().clone(),
                                        prep.get_arguments_json().clone(),
                                    );
                                    if !call.get_thought_signature().is_empty() {
                                        invoked_call.set_thought_signature(
                                            call.get_thought_signature().clone(),
                                        );
                                    }
                                    let (raw_out, was_mut, apr): (
                                        String,
                                        bool,
                                        Option<LlmPendingApproval>,
                                    ) = execute_agent_tool_call_with_client_control(
                                        engine,
                                        &invoked_call,
                                        &mut |req: &PluginToolCallRequest| {
                                            let mut scoped_req: PluginToolCallRequest = req.clone();
                                            if scoped_req.try_get_caller_thread_id().is_none() {
                                                let _: &mut PluginToolCallRequest = scoped_req
                                                    .set_caller_thread_id(
                                                        caller_tid_for_plugins.clone(),
                                                    );
                                            }
                                            plugin_dispatch(&scoped_req)
                                        },
                                        client_control,
                                    );
                                    if active_snapshot
                                        .get_frozen_tool_names()
                                        .contains(prep.get_tool_name())
                                        && raw_out.contains(HINT_UNKNOWN_TOOL)
                                    {
                                        (
                                            format_tool_unavailable_pending_compact(
                                                prep.get_tool_name(),
                                                prep.get_server_name(),
                                            ),
                                            false,
                                            None,
                                        )
                                    } else {
                                        (raw_out, was_mut, apr)
                                    }
                                }
                            }
                            Err(err_json) => (err_json, false, None),
                        }
                    } else if let Some(val_err) = preflight.try_get_validation_error() {
                        (
                            format_tool_error_with_hint(
                                call.get_name(),
                                RPC_ERR_BAD_REQUEST,
                                val_err,
                                HINT_RUNTIME_RPC_ERROR,
                            ),
                            false,
                            None,
                        )
                    } else {
                        let mut normalized_call: LlmToolCall = LlmToolCall::new(
                            call.get_call_id().clone(),
                            call.get_name().clone(),
                            normalized_args.clone(),
                        );
                        if !call.get_thought_signature().is_empty() {
                            normalized_call
                                .set_thought_signature(call.get_thought_signature().clone());
                        }
                        let (raw_out, was_mut, apr): (String, bool, Option<LlmPendingApproval>) =
                            execute_agent_tool_call_with_client_control(
                                engine,
                                &normalized_call,
                                &mut |req: &PluginToolCallRequest| {
                                    let mut scoped_req: PluginToolCallRequest = req.clone();
                                    if scoped_req.try_get_caller_thread_id().is_none() {
                                        let _: &mut PluginToolCallRequest = scoped_req
                                            .set_caller_thread_id(caller_tid_for_plugins.clone());
                                    }
                                    plugin_dispatch(&scoped_req)
                                },
                                client_control,
                            );
                        if active_snapshot
                            .get_frozen_tool_names()
                            .contains(call.get_name())
                            && raw_out.contains(HINT_UNKNOWN_TOOL)
                        {
                            (
                                format_tool_unavailable_pending_compact(call.get_name(), ""),
                                false,
                                None,
                            )
                        } else {
                            (raw_out, was_mut, apr)
                        }
                    };
                    let tool_ms: f32 = tool_start.elapsed().as_secs_f32() * 1000.0;
                    let tool_dur_ms: u64 = tool_start.elapsed().as_millis() as u64;
                    let halt_now: bool = maybe_approval.is_some();
                    (
                        (
                            raw_tool_json,
                            mutated,
                            maybe_approval,
                            tool_ms,
                            subagent_rep,
                        ),
                        tool_dur_ms,
                        halt_now,
                    )
                },
            );
        if sched_stats.get_max_parallelism_observed() > 1 {
            raw_spans.push((
                format!(
                    "{TOOL_SCHED_TRACE_PREFIX} (waves={}, max_par={}, saved={}ms)",
                    sched_stats.get_wave_count(),
                    sched_stats.get_max_parallelism_observed(),
                    sched_stats.get_saved_ms()
                ),
                sched_stats.get_wall_duration_ms() as f32,
                DynamicTone::Primary,
            ));
        }
        for (idx, maybe_out) in batch_outputs.into_iter().enumerate() {
            let Some((raw_tool_json, mutated, maybe_approval, tool_ms, maybe_subagent_rep)) =
                maybe_out
            else {
                continue;
            };
            let call: &LlmToolCall = &calls[idx];
            let preflight: &PreFlightValidationResult = &preflights[idx];
            let mut active_record: AgentCallRecord = active_records[idx].clone();
            let tool_dur_ms: u64 = tool_ms.max(0.0) as u64;
            if mutated {
                workspace_mutated = true;
            }
            if let Some((rep_agent_id, rep_mode, rep)) = maybe_subagent_rep {
                let _: u64 = harness_log.append(
                    current_llm_epoch_ms(),
                    SessionEventKind::SubagentReport {
                        agent_id: rep_agent_id,
                        mode: rep_mode,
                        status: rep.get_status(),
                        summary: rep.get_summary().clone(),
                        artifacts: rep.get_artifacts().clone(),
                    },
                );
            }
            if let Some(mut approval) = maybe_approval {
                approval.set_tool_call_id(call.get_call_id().clone());
                approval.set_tool_name(call.get_name().clone());
                let approval_note: String = format!(
                    "Awaiting approval ({}): {}",
                    approval.get_approval_id(),
                    approval.get_reason()
                );
                active_record.set_status(AgentCallStatus::AwaitingApproval);
                active_record.set_duration_ms(tool_dur_ms);
                active_record.set_output_text(approval_note);
                on_event(LlmStreamEvent::CallFinished(active_record.clone()));
                call_records.push(active_record);
                pending_approvals.push(approval);
                step_paused_for_approval = true;
                raw_spans.push((
                    format!("tool.{} (awaiting approval)", call.get_name()),
                    tool_ms,
                    DynamicTone::Warning,
                ));
                continue;
            }
            let is_err: bool = is_tool_result_error(&raw_tool_json);
            if !is_err {
                let succ_next: u64 = metrics.get_tool_calls_succeeded().saturating_add(1);
                let _: &mut CoordinationMetrics = metrics.set_tool_calls_succeeded(succ_next);
                if let Some(rel_path) = preflight
                    .get_repaired_args()
                    .get(JKEY_PATH)
                    .and_then(Value::as_str)
                    .filter(|p: &&str| !p.trim().is_empty())
                {
                    let abs_path: PathBuf = engine.workspace_root().join(rel_path);
                    let deltas: Vec<InstructionDelta> =
                        instructions_engine.on_file_tool_completed(call.get_name(), &abs_path);
                    step_instruction_deltas.extend(deltas);
                }
            }
            let trace_output: String =
                budget_tool_output(&raw_tool_json, MAX_CALL_RECORD_OUTPUT_CHARS);
            active_record.set_status(if is_err {
                AgentCallStatus::Failed
            } else {
                AgentCallStatus::Succeeded
            });
            active_record.set_duration_ms(tool_dur_ms);
            active_record.set_output_text(trace_output);
            on_event(LlmStreamEvent::CallFinished(active_record.clone()));
            call_records.push(active_record);
            let mut budgeted_json: String =
                budget_tool_output(&raw_tool_json, MAX_TOOL_OUTPUT_CHARS);
            let (advisor_hint, loop_prevented): (Option<String>, bool) = advisor.record_outcome(
                call.get_name(),
                preflight.get_target_key(),
                &raw_tool_json,
                is_err,
            );
            if loop_prevented {
                let loops_next: u64 = metrics.get_doom_loops_prevented().saturating_add(1);
                let _: &mut CoordinationMetrics = metrics.set_doom_loops_prevented(loops_next);
            }
            if let Some(hint_text) = advisor_hint {
                budgeted_json = inject_loop_guard_hint(&budgeted_json, &hint_text);
            }
            on_event(LlmStreamEvent::MetricsUpdated(metrics.clone()));
            total_tools += 1;
            raw_spans.push((
                format!("tool.{}", call.get_name()),
                tool_ms,
                if is_err {
                    DynamicTone::Warning
                } else {
                    DynamicTone::Success
                },
            ));
            let mut tool_msg: LlmChatMessage =
                LlmChatMessage::new(LlmMessageRole::Tool, budgeted_json);
            tool_msg.set_tool_call_id(call.get_call_id().clone());
            tool_msg.set_tool_name(call.get_name().clone());
            let _: Option<u64> = harness_log.append_llm_message(current_llm_epoch_ms(), &tool_msg);
            convo.push(tool_msg);
        }
        if step_paused_for_approval {
            suspended_convo = snapshot_suspended_convo(&convo, &calls, &pending_approvals);
            break;
        }
        if !cancel_flag.load(Ordering::Acquire) {
            ensure_complete_trailing_tool_results(&mut convo);
            let cp_convo: Vec<LlmChatMessage> = convo
                .iter()
                .filter(|msg: &&LlmChatMessage| msg.get_role() != LlmMessageRole::System)
                .cloned()
                .collect();
            if !cp_convo.is_empty() {
                on_event(LlmStreamEvent::TurnCheckpoint(cp_convo));
            }
            for delta in step_instruction_deltas.into_iter() {
                let reminder_text: String = AgentInstructionsEngine::format_delta_reminder(&delta);
                let _: u64 = harness_log.append(
                    current_llm_epoch_ms(),
                    SessionEventKind::SystemReminder {
                        source: delta.get_path().clone(),
                        content: reminder_text.clone(),
                    },
                );
                convo.push(LlmChatMessage::new(LlmMessageRole::User, reminder_text));
            }
            if !step_vision_attachments.is_empty() {
                let mut vision_msg: LlmChatMessage = LlmChatMessage::new(
                    LlmMessageRole::User,
                    VISION_TOOL_INJECTED_USER_NOTE.to_string(),
                );
                let _: &mut LlmChatMessage = vision_msg.set_attachments(step_vision_attachments);
                convo.push(vision_msg);
            }
            if subagent_report_captured.is_some() && depth > 0 {
                if let Some(rep) = subagent_report_captured.take() {
                    final_text = rep.get_summary().clone();
                }
                break;
            }
            if step_idx + 1 == max_steps && depth == 0 {
                hit_step_limit = true;
            }
        }
    }
    if hit_step_limit && !cancel_flag.load(Ordering::Acquire) && pending_approvals.is_empty() {
        let wrapup_msgs: Vec<LlmChatMessage> = prepare_step_limit_wrapup_messages(&convo);
        let wrapup_start: Instant = Instant::now();
        let mut wrapup_emitted: bool = false;
        let mut wrapup_reasoning_emitted: bool = false;
        let wrapup_epoch_meta: Option<PromptEpochCacheKeyMeta> = Some((
            active_snapshot.get_prompt_epoch(),
            active_snapshot.get_prefix_fingerprint(),
        ));
        let wrapup_thread_scope: Option<String> = active_snapshot_thread_scope(&active_snapshot);
        let wrapup_cache_key: String = derive_prompt_cache_key_for_epoch_and_thread(
            profile,
            &wrapup_msgs,
            active_snapshot.get_prompt_epoch(),
            active_snapshot.get_prefix_fingerprint(),
            wrapup_thread_scope.as_deref().unwrap_or(""),
        );
        if let Some((prev_len, prev_hash)) = prev_wire_prefix
            && (wrapup_msgs.len() < prev_len
                || hash_step_prefix(&wrapup_msgs, &wrapup_tools, &wrapup_cache_key, prev_len)
                    != prev_hash)
        {
            let next_local: u64 = metrics.get_cache_local_prefix_breaks().saturating_add(1);
            let _: &mut CoordinationMetrics = metrics.set_cache_local_prefix_breaks(next_local);
        }
        let (wrapup_res, wrapup_retries): (Result<ProviderStepResponse, String>, u32) =
            call_provider_with_retry_dispatch_counted(
                &client,
                profile,
                &resolved_key,
                &wrapup_msgs,
                &wrapup_tools,
                (
                    true,
                    cancel_flag,
                    wrapup_epoch_meta,
                    wrapup_thread_scope.as_deref(),
                ),
                &mut |is_reasoning: bool, chunk: &str| {
                    if is_reasoning {
                        if !wrapup_reasoning_emitted && !full_reasoning.is_empty() {
                            on_event(LlmStreamEvent::ReasoningDelta("\n\n".to_string()));
                        }
                        wrapup_reasoning_emitted = true;
                        on_event(LlmStreamEvent::ReasoningDelta(chunk.to_string()));
                    } else {
                        if !wrapup_emitted && !final_text.is_empty() {
                            on_event(LlmStreamEvent::Delta("\n\n".to_string()));
                        }
                        wrapup_emitted = true;
                        on_event(LlmStreamEvent::Delta(chunk.to_string()));
                    }
                },
            );
        model_request_count =
            model_request_count.saturating_add(1u32.saturating_add(wrapup_retries));
        retry_count = retry_count.saturating_add(wrapup_retries);
        if let Ok(wrapup_resp) = wrapup_res {
            if !wrapup_resp.get_reasoning_text().is_empty() {
                if !full_reasoning.is_empty() {
                    full_reasoning.push_str("\n\n");
                }
                full_reasoning.push_str(wrapup_resp.get_reasoning_text());
            }
            total_prompt = total_prompt.saturating_add(wrapup_resp.get_prompt_tokens());
            total_comp = total_comp.saturating_add(wrapup_resp.get_completion_tokens());
            if wrapup_resp.get_prompt_tokens() > 0 {
                last_prompt_tokens = wrapup_resp.get_prompt_tokens();
                last_completion_tokens = wrapup_resp.get_completion_tokens();
            }
            let wrapup_cr: u64 = metrics
                .get_cache_read_tokens()
                .saturating_add(wrapup_resp.get_cache_read_tokens());
            let wrapup_cc: u64 = metrics
                .get_cache_creation_tokens()
                .saturating_add(wrapup_resp.get_cache_creation_tokens());
            let wrapup_prompt: u64 = metrics
                .get_total_prompt_tokens()
                .saturating_add(u64::from(wrapup_resp.get_prompt_tokens()));
            let _: &mut CoordinationMetrics = metrics
                .set_cache_read_tokens(wrapup_cr)
                .set_cache_creation_tokens(wrapup_cc)
                .set_total_prompt_tokens(wrapup_prompt);
            record_step_cache_prefix_telemetry(
                &mut metrics,
                u64::from(wrapup_resp.get_prompt_tokens()),
                wrapup_resp.get_cache_read_tokens(),
                wrapup_resp.get_cache_creation_tokens(),
                &mut prev_step_prompt_tokens,
                &mut saw_cache_telemetry,
            );
            let wrapup_ms: f32 = wrapup_start.elapsed().as_secs_f32() * 1000.0;
            raw_spans.push((
                format!("llm.wrapup ({})", profile.get_model_id()),
                wrapup_ms,
                DynamicTone::Primary,
            ));
            if !wrapup_resp.get_text().trim().is_empty() {
                if !final_text.is_empty() {
                    final_text.push_str("\n\n");
                }
                final_text.push_str(wrapup_resp.get_text());
            }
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
    result.set_last_step_prompt_tokens(last_prompt_tokens);
    result.set_last_step_completion_tokens(last_completion_tokens);
    result.set_cache_read_tokens(metrics.get_cache_read_tokens());
    result.set_cache_creation_tokens(metrics.get_cache_creation_tokens());
    result.set_trace_spans(spans);
    result.set_pending_approvals(pending_approvals);
    result.set_workspace_mutated(workspace_mutated);
    result.set_suspended_convo(suspended_convo);
    result.set_call_records(call_records);
    result.set_coordination_metrics(metrics);
    result.set_reasoning_content(full_reasoning);
    result.set_dynamic_blocks(dynamic_blocks);
    result.set_model_request_count(model_request_count);
    result.set_retry_count(retry_count);
    result.set_prompt_epoch(active_snapshot.get_prompt_epoch());
    if snapshot_committed {
        result.set_committed_prompt_snapshot(Some(Box::new(active_snapshot)));
    }
    if charter_dirty || charter.has_active_content() {
        result.set_updated_charter(Some(Box::new(charter.clone())));
    }
    Ok(result)
}

/// WebAssembly stub returning an unsupported error for native coordinated streaming LLM execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
/// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
/// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
/// - `CoordinatedControlContext<'_>` - Plugin tool specs, optional persona, and optional client control handler (unused on WebAssembly).
/// - `CoordinatedRuntimeContext<'_>` - Coordination context tuple (unused on WebAssembly).
/// - `(&AtomicBool, EventFn, PluginFn)` - Cancellation and callback tuple (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn run_agent_turn_streaming_coordinated<EventFn, PluginFn>(
    _engine: &AgentRuntimeEngine,
    _profile: &ModelProviderProfile,
    _history: &[LlmChatMessage],
    _control_context: CoordinatedControlContext<'_>,
    _coord_context: CoordinatedRuntimeContext<'_>,
    _callbacks: (&AtomicBool, EventFn, PluginFn),
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// WebAssembly stub returning an unsupported error for native snapshot-pinned coordinated streaming LLM execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine (unused on WebAssembly).
/// - `&ModelProviderProfile` - Target custom model profile (unused on WebAssembly).
/// - `&[LlmChatMessage]` - Conversation message history (unused on WebAssembly).
/// - `CoordinatedControlContext<'_>` - Plugin tool specs, optional persona, and optional client control handler (unused on WebAssembly).
/// - `CoordinatedRuntimeContext<'_>` - Coordination context tuple (unused on WebAssembly).
/// - `Option<&FrozenPromptSnapshot>` - Optional frozen prompt snapshot (unused on WebAssembly).
/// - `(&AtomicBool, EventFn, PluginFn)` - Cancellation and callback tuple (unused on WebAssembly).
///
/// # Returns
///
/// - `Result<LlmAgentTurnResult, String>` - Always returns `Err(ERR_WASM_LLM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn run_agent_turn_streaming_with_snapshot<EventFn, PluginFn>(
    _engine: &AgentRuntimeEngine,
    _profile: &ModelProviderProfile,
    _history: &[LlmChatMessage],
    _control_context: CoordinatedControlContext<'_>,
    _coord_context: CoordinatedRuntimeContext<'_>,
    _initial_snapshot: Option<&FrozenPromptSnapshot>,
    _callbacks: (&AtomicBool, EventFn, PluginFn),
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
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
pub(crate) fn run_agent_turn_streaming_with_plugins<EventFn, PluginFn>(
    engine: &AgentRuntimeEngine,
    profile: &ModelProviderProfile,
    history: &[LlmChatMessage],
    plugin_context: (&[PluginToolSpec], Option<&str>),
    cancel_flag: &AtomicBool,
    on_event: EventFn,
    plugin_dispatch: PluginFn,
) -> Result<LlmAgentTurnResult, String>
where
    EventFn: FnMut(LlmStreamEvent),
    PluginFn: FnMut(&PluginToolCallRequest) -> Option<PluginToolCallResult>,
{
    let (plugin_tools, custom_system_persona): (&[PluginToolSpec], Option<&str>) = plugin_context;
    run_agent_turn_streaming_with_client_control(
        engine,
        profile,
        history,
        (plugin_tools, custom_system_persona, None),
        cancel_flag,
        on_event,
        plugin_dispatch,
    )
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
#[cfg(test)]
pub(crate) fn run_agent_turn_streaming_with_registry<EventFn>(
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
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn run_agent_turn_streaming<EventFn>(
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
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn run_agent_turn(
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
#[cfg(all(test, target_arch = "wasm32"))]
pub(crate) fn run_agent_turn_streaming<EventFn>(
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
#[cfg(all(test, target_arch = "wasm32"))]
pub(crate) fn run_agent_turn(
    _engine: &AgentRuntimeEngine,
    _profile: &ModelProviderProfile,
    _history: &[LlmChatMessage],
) -> Result<LlmAgentTurnResult, String> {
    Err(ERR_WASM_LLM_UNSUPPORTED.to_string())
}

/// Pre-checks `query` against `blackboard`'s grounded memory and formats a concise cited `[Grounded Memory]` note strictly for `Grounded` verdicts.
///
/// # Arguments
///
/// - `&CoordinationBlackboard` - Shared thread blackboard holding verified workspace facts.
/// - `&str` - User query or claim to verify against grounded memory.
///
/// # Returns
///
/// - `Option<String>` - Cited `[Grounded Memory]` note when strictly `Grounded`, or `None` for `Unknown`, `Uncertain`, and `Contradicted`.
#[must_use]
pub(crate) fn precheck_grounded_context_note(
    blackboard: &CoordinationBlackboard,
    query: &str,
) -> Option<String> {
    let trimmed: &str = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let result: GroundedPreCheckResult = blackboard.precheck_grounded_fact(trimmed);
    if result.get_verdict() != GroundedVerdictKind::Grounded {
        return None;
    }
    let answer: &str = result.get_answer().trim();
    if answer.is_empty() {
        return None;
    }
    let confidence_bps: u16 = result.get_confidence_bps();
    let citations: &Vec<String> = result.get_citations();
    if citations.is_empty() {
        Some(format!(
            "{GROUNDED_MEMORY_NOTE_PREFIX} {answer} (confidence: {confidence_bps} bps)"
        ))
    } else {
        let joined_citations: String = citations.join(GROUNDED_CITATION_SEP);
        Some(format!(
            "{GROUNDED_MEMORY_NOTE_PREFIX} {answer} (confidence: {confidence_bps} bps; citations: {joined_citations})"
        ))
    }
}
