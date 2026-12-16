use super::*;

/// Performs Tier 0 metadata-only progressive discovery across mainstream agent rule and skill roots without loading bodies.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory to scan.
/// - `Option<&Path>` - Optional user home directory for global user rules and skills (`None` keeps scan workspace-hermetic).
///
/// # Returns
///
/// - `ProgressiveContextState` - Discovered Tier 0 index with strictly zero built-ins and zero Tier 1 bodies loaded.
#[must_use]
pub(crate) fn scan_tier0_metadata(
    workspace_root: &Path,
    user_home: Option<&Path>,
) -> ProgressiveContextState {
    let mut state: ProgressiveContextState = ProgressiveContextState::new_clean();
    for (rel_file, vendor_tag) in WORKSPACE_RULE_FILES.iter() {
        let full: PathBuf = workspace_root.join(rel_file);
        if full.is_file() {
            register_rule_file(
                &mut state,
                &full,
                rel_file,
                ParsedFrontmatter::vendor_from_tag(vendor_tag),
                RuleScope::WorkspaceRoot,
                RuleActivationKind::AlwaysOn,
            );
        }
    }
    let copilot_path: PathBuf = workspace_root.join(COPILOT_INSTRUCTIONS_FILE);
    if copilot_path.is_file() {
        register_rule_file(
            &mut state,
            &copilot_path,
            COPILOT_INSTRUCTIONS_FILE,
            AgentRuleVendor::Copilot,
            RuleScope::WorkspaceRoot,
            RuleActivationKind::AlwaysOn,
        );
    }
    let cline_path: PathBuf = workspace_root.join(CLINE_RULES_FILE);
    if cline_path.is_file() {
        register_rule_file(
            &mut state,
            &cline_path,
            CLINE_RULES_FILE,
            AgentRuleVendor::Cline,
            RuleScope::WorkspaceRoot,
            RuleActivationKind::AlwaysOn,
        );
    }
    let mut seen_rule_dirs: HashSet<PathBuf> = HashSet::new();
    let mut seen_skill_dirs: HashSet<PathBuf> = HashSet::new();
    let mut seen_skill_entries: HashSet<PathBuf> = HashSet::new();
    for (rel_dir, vendor_tag) in WORKSPACE_RULE_DIRS.iter() {
        let candidate_dir: PathBuf = workspace_root.join(rel_dir);
        let canon_dir: PathBuf = canonical_or_lexical_path(&candidate_dir);
        if seen_rule_dirs.insert(canon_dir) {
            scan_rule_dir(
                &mut state,
                &candidate_dir,
                ParsedFrontmatter::vendor_from_tag(vendor_tag),
                RuleScope::WorkspaceRoot,
            );
        }
    }
    for (rel_dir, vendor_tag) in WORKSPACE_SKILL_DIRS.iter() {
        let candidate_dir: PathBuf = workspace_root.join(rel_dir);
        let canon_dir: PathBuf = canonical_or_lexical_path(&candidate_dir);
        if seen_skill_dirs.insert(canon_dir) {
            scan_skill_dir(
                &mut state,
                &candidate_dir,
                ParsedFrontmatter::vendor_from_tag(vendor_tag),
                RuleScope::WorkspaceRoot,
                &mut seen_skill_entries,
            );
        }
    }
    if let Some(home_dir) = user_home {
        for (rel_dir, vendor_tag) in USER_RULE_DIRS.iter() {
            let candidate_dir: PathBuf = home_dir.join(rel_dir);
            let canon_dir: PathBuf = canonical_or_lexical_path(&candidate_dir);
            if seen_rule_dirs.insert(canon_dir) {
                scan_rule_dir(
                    &mut state,
                    &candidate_dir,
                    ParsedFrontmatter::vendor_from_tag(vendor_tag),
                    RuleScope::GlobalUser,
                );
            }
        }
        for (rel_dir, vendor_tag) in USER_SKILL_DIRS.iter() {
            let candidate_dir: PathBuf = home_dir.join(rel_dir);
            let canon_dir: PathBuf = canonical_or_lexical_path(&candidate_dir);
            if seen_skill_dirs.insert(canon_dir) {
                scan_skill_dir(
                    &mut state,
                    &candidate_dir,
                    ParsedFrontmatter::vendor_from_tag(vendor_tag),
                    RuleScope::GlobalUser,
                    &mut seen_skill_entries,
                );
            }
        }
    }
    scan_local_mcp_configs(&mut state, workspace_root, user_home);
    state
}

/// Lazily loads a previously discovered Tier 0 skill or rule body into Tier 1 working context.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Progressive context state holding the Tier 0 index.
/// - `&str` - Discovered skill or rule identifier.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on success or discovery/filesystem error.
pub(crate) fn load_tier1_skill(
    state: &mut ProgressiveContextState,
    skill_id: &str,
) -> Result<(), String> {
    let maybe_path: Option<String> = state
        .get_discovered()
        .iter()
        .find(|item: &&SkillMetadata| item.get_id() == skill_id)
        .map(|item: &SkillMetadata| item.get_entry_path().clone());
    let Some(entry_path) = maybe_path else {
        return Err(ERR_SKILL_NOT_DISCOVERED.to_string());
    };
    let raw: String = fs::read_to_string(&entry_path)
        .map_err(|_: io::Error| ERR_READ_SKILL_FAILED.to_string())?;
    let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(&raw);
    let body: String = if parsed.get_body().trim().is_empty() {
        raw
    } else {
        parsed.get_body().clone()
    };
    state.activate_tier1(skill_id, body)
}

/// Lazily loads a Tier 2 auxiliary resource (`references/*`, `scripts/*`, `templates/*`, `assets/*`) on demand.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Progressive context state with `skill_id` already active in Tier 1.
/// - `&str` - Active skill identifier.
/// - `&str` - Safe relative path under the skill root directory.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on success or safety/filesystem error.
pub(crate) fn load_tier2_resource(
    state: &mut ProgressiveContextState,
    skill_id: &str,
    rel_path: &str,
) -> Result<(), String> {
    if !ParsedFrontmatter::is_safe_resource_rel_path(rel_path) {
        return Err(ERR_INVALID_RESOURCE_PATH.to_string());
    }
    let maybe_root: Option<String> = state
        .get_active_skills()
        .get(skill_id)
        .map(|loaded: &LoadedSkill| loaded.get_metadata().get_root_dir().clone());
    let Some(root_dir) = maybe_root else {
        return Err(ERR_SKILL_NOT_LOADED.to_string());
    };
    let resolved: PathBuf = resolve_workspace_path(Path::new(&root_dir), rel_path)?;
    if !resolved.is_file() {
        return Err(ERR_RESOURCE_NOT_FOUND.to_string());
    }
    let content: String =
        fs::read_to_string(&resolved).map_err(|_: io::Error| ERR_RESOURCE_NOT_FOUND.to_string())?;
    state.attach_tier2_resource(skill_id, rel_path.to_string(), content)
}

/// Registers filesystem-backed Tier 0/1/2 skill packs declared by an enabled plugin without adding built-in prompts.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive context state receiving Tier 0 metadata.
/// - `&str` - Owning enabled plugin identifier.
/// - `&Path` - Canonical local root directory of the plugin containing its skill markdown files.
/// - `&[PluginSkillPackSpec]` - Skill pack descriptors declared in the plugin manifest.
///
/// # Returns
///
/// - `usize` - Number of valid filesystem-backed plugin skills indexed into Tier 0 metadata.
pub(crate) fn register_plugin_skill_packs(
    state: &mut ProgressiveContextState,
    plugin_id: &str,
    plugin_root: &Path,
    packs: &[PluginSkillPackSpec],
) -> usize {
    let mut registered: usize = 0;
    for pack in packs.iter() {
        let Ok(clean_rel) = PluginManifest::sanitize_rel_path(pack.get_relative_markdown_path())
        else {
            continue;
        };
        let entry_file: PathBuf = plugin_root.join(&clean_rel);
        if !entry_file.is_file() {
            continue;
        }
        let skill_root: &Path = entry_file.parent().unwrap_or(plugin_root);
        let prefix: String = peek_metadata_prefix(&entry_file);
        let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(&prefix);
        let name: String = if !pack.get_name().trim().is_empty() {
            pack.get_name().trim().to_string()
        } else if !parsed.get_name().trim().is_empty() {
            parsed.get_name().clone()
        } else {
            pack.get_id().clone()
        };
        let description: String = if !pack.get_description().trim().is_empty() {
            pack.get_description().trim().to_string()
        } else if !parsed.get_description().trim().is_empty() {
            parsed.get_description().clone()
        } else {
            first_heading_or_default(parsed.get_body())
        };
        let resources: Vec<String> = enumerate_tier2_resources(skill_root);
        let skill_id: String = format!("{PLUGIN_SKILL_ID_PREFIX}{plugin_id}:{}", pack.get_id());
        let mut meta: SkillMetadata = SkillMetadata::new(
            skill_id,
            name.clone(),
            description.clone(),
            AgentRuleVendor::AgentSkills,
            RuleScope::GlobalUser,
            entry_file.to_string_lossy().to_string(),
        );
        meta.set_root_dir(skill_root.to_string_lossy().to_string());
        meta.set_estimated_meta_tokens(
            ParsedFrontmatter::estimate_tokens(&name)
                + ParsedFrontmatter::estimate_tokens(&description),
        );
        meta.set_resource_paths(resources);
        meta.set_globs(parsed.get_globs().clone());
        meta.set_activation(parsed.get_activation());
        state.register_discovered(meta);
        registered += 1;
    }
    registered
}

/// Indexes Tier 0 progressive skill packs from all currently enabled plugins in `registry` that have a local source directory.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive context state receiving Tier 0 metadata.
/// - `&PluginRegistry` - Active microkernel plugin registry.
///
/// # Returns
///
/// - `usize` - Total count of enabled plugin skills indexed into Tier 0 metadata.
pub(crate) fn register_enabled_registry_skill_packs(
    state: &mut ProgressiveContextState,
    registry: &PluginRegistry,
) -> usize {
    let mut total: usize = 0;
    for snap in registry.snapshots().iter() {
        if !snap.get_enabled() {
            continue;
        }
        let manifest: &PluginManifest = snap.get_manifest();
        if manifest.get_skill_packs().is_empty() {
            continue;
        }
        let Some(entrypoint) = manifest.entrypoint_ref() else {
            continue;
        };
        let src_dir: &str = entrypoint.get_source_dir().trim();
        if src_dir.is_empty() {
            continue;
        }
        total += register_plugin_skill_packs(
            state,
            manifest.get_id(),
            Path::new(src_dir),
            manifest.get_skill_packs(),
        );
    }
    total
}

/// Reads at most `TIER0_METADATA_PEEK_BYTES` from `path` for lightweight Tier 0 metadata indexing.
///
/// # Arguments
///
/// - `&Path` - Source markdown file path.
///
/// # Returns
///
/// - `String` - Prefix UTF-8 string containing YAML frontmatter and initial header lines.
fn peek_metadata_prefix(path: &Path) -> String {
    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    let mut buf: Vec<u8> = vec![0_u8; TIER0_METADATA_PEEK_BYTES];
    let Ok(read_len) = file.read(&mut buf) else {
        return String::new();
    };
    buf.truncate(read_len);
    String::from_utf8_lossy(&buf).to_string()
}

/// Indexes a single standalone rule file into Tier 0 metadata without retaining its full body.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state.
/// - `&Path` - Absolute path to the rule file.
/// - `&str` - Display label or workspace-relative path.
/// - `AgentRuleVendor` - Owning mainstream agent specification.
/// - `RuleScope` - Scope precedence level.
/// - `RuleActivationKind` - Default activation posture when frontmatter specifies none.
fn register_rule_file(
    state: &mut ProgressiveContextState,
    file_path: &Path,
    fallback_name: &str,
    vendor: AgentRuleVendor,
    scope: RuleScope,
    default_activation: RuleActivationKind,
) {
    let prefix: String = peek_metadata_prefix(file_path);
    let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(&prefix);
    let name: String = if parsed.get_name().is_empty() {
        fallback_name.to_string()
    } else {
        parsed.get_name().clone()
    };
    let description: String = if parsed.get_description().is_empty() {
        first_heading_or_default(parsed.get_body())
    } else {
        parsed.get_description().clone()
    };
    let activation: RuleActivationKind =
        if !parsed.get_globs().is_empty() || !parsed.get_fields().is_empty() {
            parsed.get_activation()
        } else {
            default_activation
        };
    let root_dir: String = file_path
        .parent()
        .map(|parent: &Path| parent.to_string_lossy().to_string())
        .unwrap_or_default();
    let id: String = format!(
        "{}:{fallback_name}",
        vendor.display_name().to_ascii_lowercase()
    );
    let mut meta: SkillMetadata = SkillMetadata::new(
        id,
        name.clone(),
        description.clone(),
        vendor,
        scope,
        file_path.to_string_lossy().to_string(),
    );
    meta.set_root_dir(root_dir);
    meta.set_estimated_meta_tokens(
        ParsedFrontmatter::estimate_tokens(&name)
            + ParsedFrontmatter::estimate_tokens(&description),
    );
    meta.set_globs(parsed.get_globs().clone());
    meta.set_activation(activation);
    state.register_discovered(meta);
}

/// Scans a vendor rules directory (`.cursor/rules`, `.claude/rules`, `.gemini/rules`) for `.md`/`.mdc` entries.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state.
/// - `&Path` - Directory containing progressive rule files.
/// - `AgentRuleVendor` - Owning mainstream agent vendor.
/// - `RuleScope` - Scope precedence level.
fn scan_rule_dir(
    state: &mut ProgressiveContextState,
    dir: &Path,
    vendor: AgentRuleVendor,
    scope: RuleScope,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|res: Result<DirEntry, io::Error>| res.ok())
        .map(|entry: DirEntry| entry.path())
        .collect();
    paths.sort();
    for path in paths.into_iter() {
        if !path.is_file() {
            continue;
        }
        let ext: String = path
            .extension()
            .and_then(|val: &OsStr| val.to_str())
            .map(|val: &str| val.to_ascii_lowercase())
            .unwrap_or_default();
        if ext != RULE_EXT_MD && ext != RULE_EXT_MDC {
            continue;
        }
        let stem: String = path
            .file_name()
            .and_then(|val: &OsStr| val.to_str())
            .unwrap_or(DEFAULT_RULE_DESCRIPTION)
            .to_string();
        register_rule_file(
            state,
            &path,
            &stem,
            vendor,
            scope,
            RuleActivationKind::ModelDecision,
        );
    }
}

/// Scans a vendor skills directory (`<root>/<skill>/SKILL.md`) and indexes Tier 0 metadata plus Tier 2 resource paths.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state.
/// - `&Path` - Parent skills directory.
/// - `AgentRuleVendor` - Owning mainstream agent vendor.
/// - `RuleScope` - Scope precedence level.
/// - `&mut HashSet<PathBuf>` - Canonical physical skill directory set used to avoid duplicate scans across symlinked or aliased scopes.
fn scan_skill_dir(
    state: &mut ProgressiveContextState,
    dir: &Path,
    vendor: AgentRuleVendor,
    scope: RuleScope,
    seen_skill_entries: &mut HashSet<PathBuf>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(|res: Result<DirEntry, io::Error>| res.ok())
        .map(|entry: DirEntry| entry.path())
        .filter(|path: &PathBuf| path.is_dir())
        .collect();
    dirs.sort();
    for skill_root in dirs.into_iter() {
        let canon_skill: PathBuf = canonical_or_lexical_path(&skill_root);
        if !seen_skill_entries.insert(canon_skill) {
            continue;
        }
        let entry_file: PathBuf = skill_root.join(SKILL_ENTRY_FILE_NAME);
        if !entry_file.is_file() {
            continue;
        }
        let dir_name: String = skill_root
            .file_name()
            .and_then(|val: &OsStr| val.to_str())
            .unwrap_or(SKILL_ENTRY_FILE_NAME)
            .to_string();
        let prefix: String = peek_metadata_prefix(&entry_file);
        let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(&prefix);
        let name: String = if parsed.get_name().is_empty() {
            dir_name.clone()
        } else {
            parsed.get_name().clone()
        };
        let description: String = if parsed.get_description().is_empty() {
            first_heading_or_default(parsed.get_body())
        } else {
            parsed.get_description().clone()
        };
        let resources: Vec<String> = enumerate_tier2_resources(&skill_root);
        let mut meta: SkillMetadata = SkillMetadata::new(
            name.clone(),
            name.clone(),
            description.clone(),
            vendor,
            scope,
            entry_file.to_string_lossy().to_string(),
        );
        meta.set_root_dir(skill_root.to_string_lossy().to_string());
        meta.set_estimated_meta_tokens(
            ParsedFrontmatter::estimate_tokens(&name)
                + ParsedFrontmatter::estimate_tokens(&description),
        );
        meta.set_resource_paths(resources);
        meta.set_globs(parsed.get_globs().clone());
        meta.set_activation(parsed.get_activation());
        state.register_discovered(meta);
    }
}

/// Recursively enumerates all sub-files inside `skill_root` (excluding `SKILL.md` and cache/VCS dirs) without reading file contents.
///
/// # Arguments
///
/// - `&Path` - Owning skill root directory.
///
/// # Returns
///
/// - `Vec<String>` - Sorted normalized relative paths for every sub-file inside the skill folder.
fn enumerate_tier2_resources(skill_root: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    collect_skill_subfiles(skill_root, skill_root, 0, &mut found);
    found.sort();
    found
}

/// Recursively walks `cur_dir` collecting safe relative file paths under `skill_root` up to bounded depth and count.
///
/// # Arguments
///
/// - `&Path` - Owning skill root directory.
/// - `&Path` - Current directory being traversed.
/// - `usize` - Current recursion depth (`<= 6`).
/// - `&mut Vec<String>` - Output list of relative sub-file paths.
fn collect_skill_subfiles(
    skill_root: &Path,
    cur_dir: &Path,
    depth: usize,
    found: &mut Vec<String>,
) {
    if depth > 6 || found.len() >= 200 {
        return;
    }
    let Ok(entries) = fs::read_dir(cur_dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|res: Result<DirEntry, io::Error>| res.ok())
        .map(|entry: DirEntry| entry.path())
        .collect();
    paths.sort();
    for path in paths.into_iter() {
        if found.len() >= 200 {
            break;
        }
        let name: &str = path
            .file_name()
            .and_then(|val: &OsStr| val.to_str())
            .unwrap_or("");
        if name.is_empty()
            || name == ".git"
            || name == "__pycache__"
            || name == "node_modules"
            || name == "target"
            || name == ".DS_Store"
        {
            continue;
        }
        if path.is_dir() {
            collect_skill_subfiles(skill_root, &path, depth + 1, found);
        } else if path.is_file()
            && let Ok(rel) = path.strip_prefix(skill_root)
        {
            let norm: String = rel.to_string_lossy().replace('\\', "/");
            if norm != SKILL_ENTRY_FILE_NAME && ParsedFrontmatter::is_safe_resource_rel_path(&norm)
            {
                found.push(norm);
            }
        }
    }
}

/// Extracts the first non-empty heading or text line from a Markdown body for fallback Tier 0 descriptions.
///
/// # Arguments
///
/// - `&str` - Markdown body prefix.
///
/// # Returns
///
/// - `String` - Concise single-line description.
fn first_heading_or_default(body: &str) -> String {
    for line in body.lines() {
        let trimmed: &str = line.trim().trim_start_matches('#').trim();
        if !trimmed.is_empty() {
            return trimmed.chars().take(120).collect();
        }
    }
    DEFAULT_RULE_DESCRIPTION.to_string()
}

/// Scans standard workspace and user-home MCP configuration files in strictly read-only mode.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state populated with discovered MCP servers.
/// - `&Path` - Workspace root directory.
/// - `Option<&Path>` - Optional user home directory (`None` keeps scan workspace-hermetic).
fn scan_local_mcp_configs(
    state: &mut ProgressiveContextState,
    workspace_root: &Path,
    user_home: Option<&Path>,
) {
    let mut seen_files: HashSet<PathBuf> = HashSet::new();
    for rel_file in WORKSPACE_MCP_CONFIG_FILES.iter() {
        let full: PathBuf = workspace_root.join(rel_file);
        if full.is_file() && seen_files.insert(canonical_or_lexical_path(&full)) {
            scan_single_mcp_config(state, &full, RuleScope::WorkspaceRoot);
        }
    }
    if let Some(home_dir) = user_home {
        for rel_file in USER_MCP_CONFIG_FILES.iter() {
            let full: PathBuf = home_dir.join(rel_file);
            if full.is_file() && seen_files.insert(canonical_or_lexical_path(&full)) {
                scan_single_mcp_config(state, &full, RuleScope::GlobalUser);
            }
        }
    }
}

/// Parses a single JSON or TOML MCP configuration file without retaining secret environment variable values.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state.
/// - `&Path` - Path to the MCP configuration file on disk.
/// - `RuleScope` - Scope where the configuration file was discovered.
fn scan_single_mcp_config(state: &mut ProgressiveContextState, path: &Path, scope: RuleScope) {
    let Ok(raw) = fs::read_to_string(path) else {
        return;
    };
    let source_path: String = path.to_string_lossy().to_string();
    let is_toml: bool = path
        .extension()
        .and_then(|ext: &OsStr| ext.to_str())
        .map(|ext: &str| ext.eq_ignore_ascii_case("toml"))
        .unwrap_or(false);
    if is_toml {
        parse_mcp_toml_entries(state, &raw, &source_path, scope);
    } else {
        parse_mcp_json_entries(state, &raw, &source_path, scope);
    }
}

/// Extracts `mcpServers` or `servers` entries from a JSON MCP configuration document.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state.
/// - `&str` - Raw JSON configuration text.
/// - `&str` - Canonical source file path.
/// - `RuleScope` - Scope where the configuration file was discovered.
fn parse_mcp_json_entries(
    state: &mut ProgressiveContextState,
    raw: &str,
    source_path: &str,
    scope: RuleScope,
) {
    let Ok(root) = from_str::<Value>(raw) else {
        return;
    };
    let Some(obj) = root.as_object() else {
        return;
    };
    for key in ["mcpServers", "servers"].iter() {
        let Some(map) = obj.get(*key).and_then(|val: &Value| val.as_object()) else {
            continue;
        };
        let mut names: Vec<&String> = map.keys().collect();
        names.sort();
        for name in names.into_iter() {
            let Some(entry) = map.get(name).and_then(|val: &Value| val.as_object()) else {
                continue;
            };
            let command: String = entry
                .get(MCP_CONFIG_KEY_COMMAND)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let url: String = entry
                .get("url")
                .or_else(|| entry.get("serverUrl"))
                .or_else(|| entry.get("httpUrl"))
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let explicit_type: String = entry
                .get("type")
                .or_else(|| entry.get("transport"))
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let (transport, command_or_url): (String, String) = if !command.is_empty() {
                (MCP_TRANSPORT_STDIO.to_string(), command)
            } else if !url.is_empty() {
                let tr: &str = if explicit_type == MCP_TRANSPORT_SSE {
                    MCP_TRANSPORT_SSE
                } else {
                    MCP_TRANSPORT_HTTP
                };
                (tr.to_string(), url)
            } else if !explicit_type.is_empty() {
                (explicit_type, String::new())
            } else {
                (MCP_TRANSPORT_UNKNOWN.to_string(), String::new())
            };
            let args: Vec<String> = entry
                .get(MCP_CONFIG_KEY_ARGS)
                .and_then(|v: &Value| v.as_array())
                .map(|arr: &Vec<Value>| {
                    arr.iter()
                        .filter_map(|item: &Value| item.as_str().map(|s: &str| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let mut env_keys: Vec<String> = entry
                .get("env")
                .and_then(|v: &Value| v.as_object())
                .map(|env_map: &Map<String, Value>| env_map.keys().cloned().collect())
                .unwrap_or_default();
            env_keys.sort();
            let disabled: bool = entry
                .get(MCP_CONFIG_KEY_DISABLED)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false)
                || entry
                    .get(MCP_CONFIG_KEY_ENABLED)
                    .and_then(|v: &Value| v.as_bool())
                    .map(|en: bool| !en)
                    .unwrap_or(false);
            let mut server: DiscoveredMcpServer = DiscoveredMcpServer::new(
                name.clone(),
                scope,
                transport,
                command_or_url,
                source_path.to_string(),
            );
            server.set_args(args);
            server.set_env_keys(env_keys);
            server.set_disabled(disabled);
            state.register_mcp_server(server);
        }
    }
}

/// Extracts `[mcp_servers.<name>]` entries from a TOML configuration file such as `~/.codex/config.toml`.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state.
/// - `&str` - Raw TOML text.
/// - `&str` - Canonical source file path.
/// - `RuleScope` - Scope where the configuration file was discovered.
fn parse_mcp_toml_entries(
    state: &mut ProgressiveContextState,
    raw: &str,
    source_path: &str,
    scope: RuleScope,
) {
    let mut current_name: Option<String> = None;
    let mut current_in_env: bool = false;
    let mut command: String = String::new();
    let mut url: String = String::new();
    let mut args: Vec<String> = Vec::new();
    let mut env_keys: Vec<String> = Vec::new();
    let mut disabled: bool = false;
    let flush: McpTomlFlush = |st: &mut ProgressiveContextState,
                               name_opt: &mut Option<String>,
                               source_path: &str,
                               scope: RuleScope,
                               cmd: &mut String,
                               u: &mut String,
                               a: &mut Vec<String>,
                               ek: &mut Vec<String>,
                               dis: &mut bool| {
        if let Some(name) = name_opt.take() {
            let (transport, target): (String, String) = if !cmd.is_empty() {
                (MCP_TRANSPORT_STDIO.to_string(), cmd.clone())
            } else if !u.is_empty() {
                (MCP_TRANSPORT_HTTP.to_string(), u.clone())
            } else {
                (MCP_TRANSPORT_UNKNOWN.to_string(), String::new())
            };
            ek.sort();
            let mut server: DiscoveredMcpServer =
                DiscoveredMcpServer::new(name, scope, transport, target, source_path.to_string());
            server.set_args(a.clone());
            server.set_env_keys(ek.clone());
            server.set_disabled(*dis);
            st.register_mcp_server(server);
        }
        cmd.clear();
        u.clear();
        a.clear();
        ek.clear();
        *dis = false;
    };
    for line in raw.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let header: &str = trimmed[1..trimmed.len() - 1].trim();
            if let Some(rest) = header.strip_prefix("mcp_servers.") {
                if let Some(base_name) = rest.strip_suffix(".env") {
                    let clean_name: String = base_name.trim_matches('"').to_string();
                    if current_name.as_deref() != Some(clean_name.as_str()) {
                        flush(
                            state,
                            &mut current_name,
                            source_path,
                            scope,
                            &mut command,
                            &mut url,
                            &mut args,
                            &mut env_keys,
                            &mut disabled,
                        );
                        current_name = Some(clean_name);
                    }
                    current_in_env = true;
                } else {
                    flush(
                        state,
                        &mut current_name,
                        source_path,
                        scope,
                        &mut command,
                        &mut url,
                        &mut args,
                        &mut env_keys,
                        &mut disabled,
                    );
                    current_name = Some(rest.trim_matches('"').to_string());
                    current_in_env = false;
                }
            } else {
                flush(
                    state,
                    &mut current_name,
                    source_path,
                    scope,
                    &mut command,
                    &mut url,
                    &mut args,
                    &mut env_keys,
                    &mut disabled,
                );
                current_in_env = false;
            }
            continue;
        }
        if current_name.is_none() {
            continue;
        }
        let Some((k_raw, v_raw)) = trimmed.split_once('=') else {
            continue;
        };
        let key: &str = k_raw.trim().trim_matches('"');
        let val: &str = v_raw.trim();
        if current_in_env {
            if !key.is_empty() {
                env_keys.push(key.to_string());
            }
            continue;
        }
        if key == MCP_CONFIG_KEY_COMMAND {
            command = val.trim_matches('"').to_string();
        } else if key == "url" {
            url = val.trim_matches('"').to_string();
        } else if (key == MCP_CONFIG_KEY_ENABLED && val == MCP_TOML_BOOL_FALSE)
            || (key == MCP_CONFIG_KEY_DISABLED && val == MCP_TOML_BOOL_TRUE)
        {
            disabled = true;
        } else if key == MCP_CONFIG_KEY_ARGS && val.starts_with('[') && val.ends_with(']') {
            let inner: &str = &val[1..val.len() - 1];
            args = inner
                .split(',')
                .map(|tok: &str| tok.trim().trim_matches('"').trim_matches('\'').to_string())
                .filter(|tok: &String| !tok.is_empty())
                .collect();
        }
    }
    flush(
        state,
        &mut current_name,
        source_path,
        scope,
        &mut command,
        &mut url,
        &mut args,
        &mut env_keys,
        &mut disabled,
    );
}
