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

/// Scans standard workspace, user-home, and plugin MCP configuration files in strictly read-only mode without retaining secret values.
///
/// # Arguments
///
/// - `&mut ProgressiveContextState` - Target progressive state populated with redacted MCP server descriptors.
/// - `&Path` - Workspace root directory.
/// - `Option<&Path>` - Optional user home directory (`None` keeps scan workspace-hermetic).
pub(crate) fn scan_local_mcp_configs(
    state: &mut ProgressiveContextState,
    workspace_root: &Path,
    user_home: Option<&Path>,
) {
    let candidates: Vec<McpConfigCandidate> =
        collect_mcp_config_candidates(workspace_root, user_home);
    for (full, scope, plugin_root) in candidates.into_iter() {
        let ctx: McpExpandContext<'_> = McpExpandContext {
            workspace_root,
            user_home,
            plugin_root: plugin_root.as_deref(),
            resolve_env_vars: false,
        };
        for raw_srv in parse_single_mcp_config(&full, scope, &ctx).into_iter() {
            state.register_mcp_server(raw_srv.discovered);
        }
    }
}

/// Resolves a runnable [`McpServerSpec`] on demand from `discovered`'s source config file without persisting secret values.
///
/// # Arguments
///
/// - `&DiscoveredMcpServer` - Redacted MCP server descriptor returned by local discovery.
/// - `&Path` - Workspace root directory used for placeholder expansion and project matching.
/// - `Option<&Path>` - Optional user home directory used for placeholder expansion and plugin-root detection.
/// - `&[String]` - Optional additional environment variable keys populated from host environment when absent.
///
/// # Returns
///
/// - `McpServerSpec` - Runnable transport specification with expanded target, args, environment, and HTTP headers.
pub(crate) fn resolve_mcp_server_spec(
    discovered: &DiscoveredMcpServer,
    workspace_root: &Path,
    user_home: Option<&Path>,
    fallback_env_keys: &[String],
) -> McpServerSpec {
    let source_path: &Path = Path::new(discovered.get_source_path());
    let plugin_root: Option<PathBuf> = infer_mcp_plugin_root(source_path, user_home);
    let ctx: McpExpandContext<'_> = McpExpandContext {
        workspace_root,
        user_home,
        plugin_root: plugin_root.as_deref(),
        resolve_env_vars: true,
    };
    let mut env_map: BTreeMap<String, String> = BTreeMap::new();
    let mut headers_map: BTreeMap<String, String> = BTreeMap::new();
    let mut resolved_desc: DiscoveredMcpServer = discovered.clone();
    if !discovered.get_source_path().is_empty() && source_path.is_file() {
        let entries: Vec<McpRawServer> =
            parse_single_mcp_config(source_path, discovered.get_scope(), &ctx);
        let mut best_match: Option<McpRawServer> = None;
        for item in entries.into_iter() {
            if item.discovered.get_name() != discovered.get_name() {
                continue;
            }
            let wins: bool = best_match.as_ref().is_none_or(|cur: &McpRawServer| {
                item.discovered.get_scope() >= cur.discovered.get_scope()
            });
            if wins {
                best_match = Some(item);
            }
        }
        if let Some(matched) = best_match {
            resolved_desc = matched.discovered;
            env_map = matched.env;
            headers_map = matched.headers;
        }
    }
    let expanded_target: String = expand_mcp_value(resolved_desc.get_command_or_url(), &ctx);
    let expanded_args: Vec<String> = resolved_desc
        .get_args()
        .iter()
        .map(|arg: &String| expand_mcp_value(arg, &ctx))
        .collect();
    for key in fallback_env_keys.iter() {
        if !env_map.contains_key(key)
            && let Ok(val) = env::var(key)
        {
            let _: Option<String> = env_map.insert(key.clone(), val);
        }
    }
    let transport: McpTransportKind =
        McpTransportKind::from_label_or_target(resolved_desc.get_transport(), &expanded_target);
    let mut spec: McpServerSpec =
        McpServerSpec::new(resolved_desc.get_name().clone(), transport, expanded_target);
    let _: &mut McpServerSpec = spec
        .set_args(expanded_args)
        .set_env(env_map)
        .set_headers(headers_map);
    spec
}

/// Selects the highest-precedence discovered MCP server matching `server_name` (`DirectoryLocal` > `WorkspaceRoot` > `GlobalUser`, first-wins on ties).
///
/// # Arguments
///
/// - `&[DiscoveredMcpServer]` - Discovered MCP server descriptors in scan order.
/// - `&str` - Logical server name to look up.
///
/// # Returns
///
/// - `Option<DiscoveredMcpServer>` - Highest-precedence matching descriptor when present.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn select_preferred_mcp_server(
    servers: &[DiscoveredMcpServer],
    server_name: &str,
) -> Option<DiscoveredMcpServer> {
    let mut best: Option<&DiscoveredMcpServer> = None;
    for srv in servers.iter() {
        if srv.get_name() != server_name {
            continue;
        }
        let wins: bool =
            best.is_none_or(|cur: &DiscoveredMcpServer| srv.get_scope() > cur.get_scope());
        if wins {
            best = Some(srv);
        }
    }
    best.cloned()
}

/// Infers the owning plugin root directory when `config_path` lives directly under a configured user plugin directory.
///
/// # Arguments
///
/// - `&Path` - MCP configuration file path.
/// - `Option<&Path>` - Optional user home directory.
///
/// # Returns
///
/// - `Option<PathBuf>` - Plugin root directory containing `config_path`, or `None`.
fn infer_mcp_plugin_root(config_path: &Path, user_home: Option<&Path>) -> Option<PathBuf> {
    let parent: &Path = config_path.parent()?;
    let grandparent: &Path = parent.parent()?;
    let home_dir: &Path = user_home?;
    let gp_canon: PathBuf = canonical_or_lexical_path(grandparent);
    for rel_dir in USER_MCP_PLUGIN_DIRS.iter() {
        if gp_canon == canonical_or_lexical_path(&home_dir.join(rel_dir)) {
            return Some(parent.to_path_buf());
        }
    }
    None
}

/// Collects deduplicated existing MCP configuration files in deterministic precedence order.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `Option<&Path>` - Optional user home directory.
///
/// # Returns
///
/// - `Vec<McpConfigCandidate>` - Ordered list of `(path, scope, optional_plugin_root)` entries.
fn collect_mcp_config_candidates(
    workspace_root: &Path,
    user_home: Option<&Path>,
) -> Vec<McpConfigCandidate> {
    let mut seen_files: HashSet<PathBuf> = HashSet::new();
    let mut out: Vec<McpConfigCandidate> = Vec::new();
    for rel_file in WORKSPACE_MCP_CONFIG_FILES.iter() {
        let full: PathBuf = workspace_root.join(rel_file);
        if full.is_file() && seen_files.insert(canonical_or_lexical_path(&full)) {
            out.push((full, RuleScope::WorkspaceRoot, None));
        }
    }
    if let Some(home_dir) = user_home {
        for rel_file in USER_MCP_CONFIG_FILES.iter() {
            let full: PathBuf = home_dir.join(rel_file);
            if full.is_file() && seen_files.insert(canonical_or_lexical_path(&full)) {
                out.push((full, RuleScope::GlobalUser, None));
            }
        }
        for rel_dir in USER_MCP_PLUGIN_DIRS.iter() {
            let plugins_root: PathBuf = home_dir.join(rel_dir);
            let Ok(read_dir) = fs::read_dir(&plugins_root) else {
                continue;
            };
            let mut plugin_dirs: Vec<PathBuf> = Vec::new();
            for entry in read_dir.flatten() {
                let child: PathBuf = entry.path();
                if child.is_dir() {
                    plugin_dirs.push(child);
                }
            }
            plugin_dirs.sort();
            for plugin_dir in plugin_dirs.into_iter() {
                for file_name in MCP_PLUGIN_CONFIG_FILES.iter() {
                    let full: PathBuf = plugin_dir.join(file_name);
                    if full.is_file() && seen_files.insert(canonical_or_lexical_path(&full)) {
                        out.push((full, RuleScope::GlobalUser, Some(plugin_dir.clone())));
                    }
                }
            }
        }
    }
    out
}

/// Parses a single JSON/JSONC, TOML, or YAML MCP configuration file into raw server records.
///
/// # Arguments
///
/// - `&Path` - Path to the MCP configuration file on disk.
/// - `RuleScope` - Default scope where the configuration file was discovered.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `Vec<McpRawServer>` - Parsed server records (empty when unreadable or unparseable).
fn parse_single_mcp_config(
    path: &Path,
    scope: RuleScope,
    ctx: &McpExpandContext<'_>,
) -> Vec<McpRawServer> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let source_path: String = path.to_string_lossy().to_string();
    let ext: String = path
        .extension()
        .and_then(|value: &OsStr| value.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if ext == MCP_EXT_TOML {
        parse_mcp_toml_document(&raw, &source_path, scope, ctx)
    } else if ext == MCP_EXT_YAML || ext == MCP_EXT_YML {
        parse_mcp_yaml_document(&raw, &source_path, scope, ctx)
    } else {
        let is_plugin_dot: bool = path
            .file_name()
            .and_then(|value: &OsStr| value.to_str())
            .is_some_and(|name: &str| name == MCP_FILE_PLUGIN_DOT);
        parse_mcp_json_document(&raw, &source_path, scope, is_plugin_dot, ctx)
    }
}

/// Expands path placeholders (`~`, `${PLUGIN_ROOT}`, `${CLAUDE_PLUGIN_ROOT}`, `${extensionPath}`, `${workspaceFolder}`, `${userHome}`) and optionally environment variables (`${env:VAR}`, `${VAR}`).
///
/// # Arguments
///
/// - `&str` - Raw string value from configuration.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `String` - Expanded string preserving unresolved placeholders literally.
fn expand_mcp_value(raw: &str, ctx: &McpExpandContext<'_>) -> String {
    let after_tilde: String = if let Some(home_dir) = ctx.user_home {
        let home_str: Cow<'_, str> = home_dir.to_string_lossy();
        if raw == "~" {
            home_str.into_owned()
        } else if let Some(rest) = raw.strip_prefix("~/") {
            format!("{home_str}/{rest}")
        } else if let Some(rest) = raw.strip_prefix("~\\") {
            format!("{home_str}\\{rest}")
        } else {
            raw.to_string()
        }
    } else {
        raw.to_string()
    };
    if !after_tilde.contains("${") {
        return after_tilde;
    }
    let chars: Vec<char> = after_tilde.chars().collect();
    let mut out: String = String::with_capacity(after_tilde.len());
    let mut idx: usize = 0;
    while idx < chars.len() {
        if chars[idx] == '$' && idx + 1 < chars.len() && chars[idx + 1] == '{' {
            let mut end_idx: usize = idx + 2;
            while end_idx < chars.len() && chars[end_idx] != '}' {
                end_idx += 1;
            }
            if end_idx < chars.len() {
                let token: String = chars[idx + 2..end_idx].iter().collect();
                if let Some(replacement) = resolve_mcp_placeholder(&token, ctx) {
                    out.push_str(&replacement);
                } else {
                    out.push('$');
                    out.push('{');
                    out.push_str(&token);
                    out.push('}');
                }
                idx = end_idx + 1;
                continue;
            }
        }
        out.push(chars[idx]);
        idx += 1;
    }
    out
}

/// Resolves a single `${token}` identifier against `ctx` without expanding env secrets when `resolve_env_vars` is `false`.
///
/// # Arguments
///
/// - `&str` - Inner placeholder token text between `${` and `}`.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `Option<String>` - Substituted value when known and permitted.
fn resolve_mcp_placeholder(token: &str, ctx: &McpExpandContext<'_>) -> Option<String> {
    if token == MCP_VAR_PLUGIN_ROOT
        || token == MCP_VAR_CLAUDE_PLUGIN_ROOT
        || token == MCP_VAR_EXTENSION_PATH
    {
        return ctx
            .plugin_root
            .map(|dir: &Path| dir.to_string_lossy().into_owned());
    }
    if token == MCP_VAR_WORKSPACE_FOLDER {
        return Some(ctx.workspace_root.to_string_lossy().into_owned());
    }
    if token == MCP_VAR_USER_HOME {
        return ctx
            .user_home
            .map(|dir: &Path| dir.to_string_lossy().into_owned());
    }
    if !ctx.resolve_env_vars {
        return None;
    }
    let env_name: &str = token.strip_prefix(MCP_VAR_ENV_PREFIX).unwrap_or(token);
    if !env_name.is_empty()
        && env_name
            .chars()
            .all(|ch: char| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return env::var(env_name).ok();
    }
    None
}

/// Advances past contiguous whitespace, `//` line comments, and `/* */` block comments in `chars`.
///
/// # Arguments
///
/// - `&[char]` - Character slice of a JSONC document.
/// - `usize` - Starting character index.
///
/// # Returns
///
/// - `usize` - Index of the first non-trivia character or `chars.len()`.
fn skip_jsonc_trivia(chars: &[char], start: usize) -> usize {
    let mut idx: usize = start;
    while idx < chars.len() {
        let ch: char = chars[idx];
        if ch.is_whitespace() {
            idx += 1;
        } else if ch == '/' && idx + 1 < chars.len() && chars[idx + 1] == '/' {
            idx += 2;
            while idx < chars.len() && chars[idx] != '\n' {
                idx += 1;
            }
        } else if ch == '/' && idx + 1 < chars.len() && chars[idx + 1] == '*' {
            idx += 2;
            while idx + 1 < chars.len() && !(chars[idx] == '*' && chars[idx + 1] == '/') {
                idx += 1;
            }
            idx = (idx + 2).min(chars.len());
        } else {
            break;
        }
    }
    idx
}

/// Strips JSONC `//` and `/* */` comments plus trailing commas outside quoted strings.
///
/// # Arguments
///
/// - `&str` - Raw JSON or JSONC document text.
///
/// # Returns
///
/// - `String` - Strict-JSON-compatible text ready for `serde_json`.
fn strip_jsonc(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out: String = String::with_capacity(raw.len());
    let mut idx: usize = 0;
    let mut in_string: bool = false;
    while idx < chars.len() {
        let ch: char = chars[idx];
        if in_string {
            out.push(ch);
            if ch == '\\' && idx + 1 < chars.len() {
                idx += 1;
                out.push(chars[idx]);
            } else if ch == '"' {
                in_string = false;
            }
            idx += 1;
            continue;
        }
        if ch == '"' {
            in_string = true;
            out.push(ch);
            idx += 1;
            continue;
        }
        if ch == '/' && idx + 1 < chars.len() && (chars[idx + 1] == '/' || chars[idx + 1] == '*') {
            let next_idx: usize = skip_jsonc_trivia(&chars, idx);
            out.push(' ');
            idx = next_idx;
            continue;
        }
        if ch == ',' {
            let next_idx: usize = skip_jsonc_trivia(&chars, idx + 1);
            if next_idx < chars.len() && (chars[next_idx] == '}' || chars[next_idx] == ']') {
                idx += 1;
                continue;
            }
        }
        out.push(ch);
        idx += 1;
    }
    out
}

/// Normalizes an MCP transport label and target string from command, URL, and optional explicit type.
///
/// # Arguments
///
/// - `&str` - Expanded command executable string (empty if omitted).
/// - `&str` - Expanded endpoint URL string (empty if omitted).
/// - `&str` - Lowercase explicit `type` or `transport` field (empty if omitted).
///
/// # Returns
///
/// - `(String, String)` - Normalized `(transport, command_or_url)` pair.
fn classify_mcp_transport(command: &str, url: &str, explicit_type: &str) -> (String, String) {
    let explicit_http: bool = explicit_type == MCP_TRANSPORT_HTTP
        || explicit_type == MCP_TRANSPORT_SSE
        || explicit_type == MCP_STREAMABLE_HTTP
        || explicit_type == MCP_STREAMABLE_HTTP_DASH
        || explicit_type == MCP_TRANSPORT_REMOTE;
    if explicit_http && !url.is_empty() {
        let tr: &str = if explicit_type == MCP_TRANSPORT_SSE {
            MCP_TRANSPORT_SSE
        } else {
            MCP_TRANSPORT_HTTP
        };
        (tr.to_string(), url.to_string())
    } else if !command.is_empty() {
        (MCP_TRANSPORT_STDIO.to_string(), command.to_string())
    } else if !url.is_empty() {
        (MCP_TRANSPORT_HTTP.to_string(), url.to_string())
    } else if !explicit_type.is_empty() {
        (explicit_type.to_string(), String::new())
    } else {
        (MCP_TRANSPORT_UNKNOWN.to_string(), String::new())
    }
}

/// Returns `true` when `obj` looks like an individual MCP server configuration object rather than a container map.
///
/// # Arguments
///
/// - `&Map<String, Value>` - Candidate JSON object.
///
/// # Returns
///
/// - `bool` - `true` when at least one standard MCP server descriptor field is present.
fn is_mcp_server_like(obj: &Map<String, Value>) -> bool {
    obj.contains_key(MCP_CONFIG_KEY_COMMAND)
        || obj.contains_key(MCP_KEY_URL)
        || obj.contains_key(MCP_KEY_SERVER_URL)
        || obj.contains_key(MCP_KEY_HTTP_URL)
        || obj.contains_key(MCP_KEY_ENDPOINT)
        || obj.contains_key(MCP_KEY_TYPE)
        || obj.contains_key(MCP_KEY_TRANSPORT)
}

/// Extracts string entries from a JSON string array, ignoring non-string elements.
///
/// # Arguments
///
/// - `Option<&Value>` - Optional JSON array value.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `Vec<String>` - Expanded string items.
fn extract_expanded_string_array(val: Option<&Value>, ctx: &McpExpandContext<'_>) -> Vec<String> {
    val.and_then(|item: &Value| item.as_array())
        .map(|arr: &Vec<Value>| {
            arr.iter()
                .filter_map(|elem: &Value| elem.as_str().map(|s: &str| expand_mcp_value(s, ctx)))
                .collect()
        })
        .unwrap_or_default()
}

/// Collects sorted key names and optional expanded string values from a JSON object map.
///
/// # Arguments
///
/// - `Option<&Value>` - Optional JSON object mapping string keys to values.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
/// - `&mut Vec<String>` - Output list receiving key names (values are never pushed here).
/// - `&mut BTreeMap<String, String>` - Output map receiving expanded values only when `resolve_env_vars` is `true`.
fn collect_json_kv_map(
    val: Option<&Value>,
    ctx: &McpExpandContext<'_>,
    keys_out: &mut Vec<String>,
    vals_out: &mut BTreeMap<String, String>,
) {
    let Some(map) = val.and_then(|item: &Value| item.as_object()) else {
        return;
    };
    for (k, v) in map.iter() {
        if !keys_out.contains(k) {
            keys_out.push(k.clone());
        }
        if ctx.resolve_env_vars {
            let rendered: Option<String> = if let Some(s) = v.as_str() {
                Some(expand_mcp_value(s, ctx))
            } else if v.is_number() || v.is_boolean() {
                Some(v.to_string())
            } else {
                None
            };
            if let Some(expanded) = rendered {
                let _: Option<String> = vals_out.insert(k.clone(), expanded);
            }
        }
    }
}

/// Parses a single JSON MCP server entry object with per-entry fault isolation.
///
/// # Arguments
///
/// - `&str` - Logical server name.
/// - `&Map<String, Value>` - Server configuration object.
/// - `&str` - Source configuration file path.
/// - `RuleScope` - Scope attributed to the entry.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `McpRawServer` - Parsed server record pairing redacted metadata with ephemeral secrets.
fn parse_mcp_json_entry(
    name: &str,
    entry: &Map<String, Value>,
    source_path: &str,
    scope: RuleScope,
    ctx: &McpExpandContext<'_>,
) -> McpRawServer {
    let mut command: String = String::new();
    let mut args: Vec<String> = Vec::new();
    let mut env_keys: Vec<String> = Vec::new();
    let mut env_vals: BTreeMap<String, String> = BTreeMap::new();
    if let Some(cmd_val) = entry.get(MCP_CONFIG_KEY_COMMAND) {
        if let Some(cmd_str) = cmd_val.as_str() {
            command = expand_mcp_value(cmd_str, ctx);
        } else if let Some(cmd_arr) = cmd_val.as_array() {
            let parts: Vec<String> = cmd_arr
                .iter()
                .filter_map(|item: &Value| item.as_str().map(|s: &str| expand_mcp_value(s, ctx)))
                .collect();
            if let Some((head, tail)) = parts.split_first() {
                command = head.clone();
                args = tail.to_vec();
            }
        } else if let Some(cmd_obj) = cmd_val.as_object() {
            if let Some(path_str) = cmd_obj
                .get(MCP_KEY_PATH)
                .and_then(|item: &Value| item.as_str())
            {
                command = expand_mcp_value(path_str, ctx);
            }
            args = extract_expanded_string_array(cmd_obj.get(MCP_CONFIG_KEY_ARGS), ctx);
            collect_json_kv_map(cmd_obj.get(MCP_KEY_ENV), ctx, &mut env_keys, &mut env_vals);
        }
    }
    if args.is_empty() {
        args = extract_expanded_string_array(entry.get(MCP_CONFIG_KEY_ARGS), ctx);
    }
    let url: String = entry
        .get(MCP_KEY_URL)
        .or_else(|| entry.get(MCP_KEY_SERVER_URL))
        .or_else(|| entry.get(MCP_KEY_HTTP_URL))
        .or_else(|| entry.get(MCP_KEY_ENDPOINT))
        .and_then(|item: &Value| item.as_str())
        .map(|s: &str| expand_mcp_value(s, ctx))
        .unwrap_or_default();
    let explicit_type: String = entry
        .get(MCP_KEY_TYPE)
        .or_else(|| entry.get(MCP_KEY_TRANSPORT))
        .and_then(|item: &Value| item.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let (transport, command_or_url): (String, String) =
        classify_mcp_transport(&command, &url, &explicit_type);
    collect_json_kv_map(entry.get(MCP_KEY_ENV), ctx, &mut env_keys, &mut env_vals);
    collect_json_kv_map(
        entry.get(MCP_KEY_ENVIRONMENT),
        ctx,
        &mut env_keys,
        &mut env_vals,
    );
    env_keys.sort();
    let mut header_keys: Vec<String> = Vec::new();
    let mut header_vals: BTreeMap<String, String> = BTreeMap::new();
    collect_json_kv_map(
        entry.get(MCP_KEY_HEADERS),
        ctx,
        &mut header_keys,
        &mut header_vals,
    );
    collect_json_kv_map(
        entry.get(MCP_KEY_HTTP_HEADERS),
        ctx,
        &mut header_keys,
        &mut header_vals,
    );
    header_keys.sort();
    let disabled: bool = entry
        .get(MCP_CONFIG_KEY_DISABLED)
        .and_then(|item: &Value| item.as_bool())
        .unwrap_or(false)
        || entry
            .get(MCP_CONFIG_KEY_ENABLED)
            .and_then(|item: &Value| item.as_bool())
            .is_some_and(|enabled: bool| !enabled);
    let mut server: DiscoveredMcpServer = DiscoveredMcpServer::new(
        name.to_string(),
        scope,
        transport,
        command_or_url,
        source_path.to_string(),
    );
    let _: &mut DiscoveredMcpServer = server
        .set_args(args)
        .set_env_keys(env_keys)
        .set_header_keys(header_keys)
        .set_disabled(disabled);
    McpRawServer {
        discovered: server,
        env: env_vals,
        headers: header_vals,
    }
}

/// Appends parsed MCP server entries from a sorted JSON object map into `out`, isolating malformed entries.
///
/// # Arguments
///
/// - `&Map<String, Value>` - Mapping from server name to server configuration object.
/// - `&str` - Source configuration file path.
/// - `RuleScope` - Scope attributed to extracted entries.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
/// - `bool` - When `true`, skips entries lacking any recognizable MCP server field.
/// - `&mut Vec<McpRawServer>` - Destination vector.
fn collect_mcp_json_map(
    map: &Map<String, Value>,
    source_path: &str,
    scope: RuleScope,
    ctx: &McpExpandContext<'_>,
    require_server_shape: bool,
    out: &mut Vec<McpRawServer>,
) {
    let mut names: Vec<&String> = map.keys().collect();
    names.sort();
    for name in names.into_iter() {
        let Some(entry) = map.get(name).and_then(|val: &Value| val.as_object()) else {
            continue;
        };
        if require_server_shape && !is_mcp_server_like(entry) {
            continue;
        }
        out.push(parse_mcp_json_entry(name, entry, source_path, scope, ctx));
    }
}

/// Extracts MCP server entries from JSON/JSONC documents across standard vendor schemas (`mcpServers`, `servers`, `mcp_servers`, `mcp`, `mcp.servers`, `context_servers`, `projects.<cwd>.mcpServers`, and root-level `.mcp.json`).
///
/// # Arguments
///
/// - `&str` - Raw JSON or JSONC document text.
/// - `&str` - Source configuration file path.
/// - `RuleScope` - Default scope for top-level entries.
/// - `bool` - Whether the source filename is `.mcp.json` (enabling root-level plugin map fallback).
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `Vec<McpRawServer>` - Parsed MCP server records in deterministic order.
fn parse_mcp_json_document(
    raw: &str,
    source_path: &str,
    scope: RuleScope,
    is_plugin_dot: bool,
    ctx: &McpExpandContext<'_>,
) -> Vec<McpRawServer> {
    let cleaned: String = strip_jsonc(raw);
    let Ok(root) = from_str::<Value>(&cleaned) else {
        return Vec::new();
    };
    let Some(obj) = root.as_object() else {
        return Vec::new();
    };
    let mut out: Vec<McpRawServer> = Vec::new();
    let mut matched_known_root: bool = false;
    for key in MCP_ROOT_MAP_KEYS.iter() {
        if let Some(map) = obj.get(*key).and_then(|val: &Value| val.as_object()) {
            matched_known_root = true;
            collect_mcp_json_map(map, source_path, scope, ctx, false, &mut out);
        }
    }
    if let Some(mcp_obj) = obj.get(MCP_KEY_MCP).and_then(|val: &Value| val.as_object()) {
        matched_known_root = true;
        if let Some(nested) = mcp_obj
            .get(MCP_KEY_SERVERS)
            .and_then(|val: &Value| val.as_object())
            && !is_mcp_server_like(nested)
        {
            collect_mcp_json_map(nested, source_path, scope, ctx, false, &mut out);
        } else {
            collect_mcp_json_map(mcp_obj, source_path, scope, ctx, true, &mut out);
        }
    }
    if let Some(zed_map) = obj
        .get(MCP_KEY_CONTEXT_SERVERS)
        .and_then(|val: &Value| val.as_object())
    {
        matched_known_root = true;
        collect_mcp_json_map(zed_map, source_path, scope, ctx, false, &mut out);
    }
    if let Some(projects_map) = obj
        .get(MCP_KEY_PROJECTS)
        .and_then(|val: &Value| val.as_object())
    {
        let ws_canon: PathBuf = canonical_or_lexical_path(ctx.workspace_root);
        let mut proj_keys: Vec<&String> = projects_map.keys().collect();
        proj_keys.sort();
        for proj_key in proj_keys.into_iter() {
            if canonical_or_lexical_path(Path::new(proj_key)) != ws_canon {
                continue;
            }
            if let Some(proj_obj) = projects_map
                .get(proj_key)
                .and_then(|val: &Value| val.as_object())
                && let Some(srv_map) = proj_obj
                    .get(MCP_KEY_MCP_SERVERS)
                    .and_then(|val: &Value| val.as_object())
            {
                matched_known_root = true;
                collect_mcp_json_map(
                    srv_map,
                    source_path,
                    RuleScope::WorkspaceRoot,
                    ctx,
                    false,
                    &mut out,
                );
            }
        }
    }
    if is_plugin_dot && !matched_known_root {
        collect_mcp_json_map(obj, source_path, scope, ctx, true, &mut out);
    }
    out
}

/// Extracts MCP server entries from a YAML configuration document using `protocol`'s shared `serde_yaml` helper.
///
/// # Arguments
///
/// - `&str` - Raw YAML configuration text.
/// - `&str` - Source configuration file path.
/// - `RuleScope` - Scope attributed to extracted entries.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `Vec<McpRawServer>` - Parsed MCP server records in deterministic order.
fn parse_mcp_yaml_document(
    raw: &str,
    source_path: &str,
    scope: RuleScope,
    ctx: &McpExpandContext<'_>,
) -> Vec<McpRawServer> {
    let Some(json_text) = ProgressiveContextState::extract_yaml_mcp_json(raw) else {
        return Vec::new();
    };
    let Ok(Value::Object(map)) = from_str::<Value>(&json_text) else {
        return Vec::new();
    };
    let mut out: Vec<McpRawServer> = Vec::new();
    collect_mcp_json_map(&map, source_path, scope, ctx, false, &mut out);
    out
}

/// Strips a trailing `#` comment from a TOML line while preserving `#` inside single or double quotes.
///
/// # Arguments
///
/// - `&str` - Raw TOML source line.
///
/// # Returns
///
/// - `&str` - Line slice preceding any unquoted `#` comment.
fn strip_toml_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut escaped: bool = false;
    for (byte_idx, ch) in line.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if q == '"' && ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == '#' {
            return &line[..byte_idx];
        }
    }
    line
}

/// Unquotes a single-line TOML basic (`"..."`) or literal (`'...'`) string value.
///
/// # Arguments
///
/// - `&str` - Raw TOML scalar token.
///
/// # Returns
///
/// - `String` - Unquoted UTF-8 string value.
fn unquote_toml_string(val: &str) -> String {
    let trimmed: &str = val.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        let inner: &str = &trimmed[1..trimmed.len() - 1];
        let mut out: String = String::with_capacity(inner.len());
        let mut escaped: bool = false;
        for ch in inner.chars() {
            if escaped {
                let mapped: char = match ch {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                };
                out.push(mapped);
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else {
                out.push(ch);
            }
        }
        out
    } else if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

/// Splits a TOML comma-separated slice outside single or double quoted strings.
///
/// # Arguments
///
/// - `&str` - Inner slice of a TOML array or inline table.
///
/// # Returns
///
/// - `Vec<String>` - Trimmed non-empty item slices.
fn split_toml_items(inner: &str) -> Vec<String> {
    let mut items: Vec<String> = Vec::new();
    let mut start: usize = 0;
    let mut quote: Option<char> = None;
    let mut escaped: bool = false;
    for (byte_idx, ch) in inner.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if q == '"' && ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == ',' {
            let slice: &str = inner[start..byte_idx].trim();
            if !slice.is_empty() {
                items.push(slice.to_string());
            }
            start = byte_idx + 1;
        }
    }
    let tail: &str = inner[start..].trim();
    if !tail.is_empty() {
        items.push(tail.to_string());
    }
    items
}

/// Returns `true` when all `[` delimiters opened outside quotes inside `text` have been closed.
///
/// # Arguments
///
/// - `&str` - Accumulated TOML array expression text.
///
/// # Returns
///
/// - `bool` - `true` when the array bracket depth returns to zero.
fn toml_array_is_closed(text: &str) -> bool {
    let mut quote: Option<char> = None;
    let mut escaped: bool = false;
    let mut depth: i32 = 0;
    let mut opened: bool = false;
    for ch in text.chars() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if q == '"' && ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == '[' {
            depth += 1;
            opened = true;
        } else if ch == ']' {
            depth -= 1;
        }
    }
    opened && depth <= 0
}

/// Parses a single- or multi-line TOML string array value into expanded strings.
///
/// # Arguments
///
/// - `&str` - Raw TOML array text wrapped in `[` and `]`.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `Vec<String>` - Parsed and expanded string items.
fn parse_toml_string_array(text: &str, ctx: &McpExpandContext<'_>) -> Vec<String> {
    let trimmed: &str = text.trim();
    let inner: &str = trimmed
        .strip_prefix('[')
        .and_then(|rest: &str| rest.strip_suffix(']'))
        .unwrap_or(trimmed);
    split_toml_items(inner)
        .into_iter()
        .map(|tok: String| expand_mcp_value(&unquote_toml_string(&tok), ctx))
        .filter(|tok: &String| !tok.is_empty())
        .collect()
}

/// Parses a TOML inline table `{ key = "val", ... }` into key-value pairs.
///
/// # Arguments
///
/// - `&str` - Raw TOML inline table text wrapped in `{` and `}`.
///
/// # Returns
///
/// - `Vec<(String, String)>` - Unquoted `(key, value)` pairs.
fn parse_toml_inline_table(text: &str) -> Vec<(String, String)> {
    let trimmed: &str = text.trim();
    let Some(inner) = trimmed
        .strip_prefix('{')
        .and_then(|rest: &str| rest.strip_suffix('}'))
    else {
        return Vec::new();
    };
    let mut pairs: Vec<(String, String)> = Vec::new();
    for item in split_toml_items(inner).into_iter() {
        if let Some((k_raw, v_raw)) = item.split_once('=') {
            let key: String = unquote_toml_string(k_raw);
            if !key.is_empty() {
                pairs.push((key, unquote_toml_string(v_raw)));
            }
        }
    }
    pairs
}

/// Parses a `[mcp_servers.<name>[.<subtable>]]` TOML section header into `(server_name, section_mode)`.
///
/// # Arguments
///
/// - `&str` - Inner TOML section header text without enclosing brackets.
///
/// # Returns
///
/// - `Option<(String, u8)>` - `(name, mode)` where mode is `0` server, `1` `env`, `2` `http_headers`, `3` `env_http_headers`, or `4` ignored nested subtable.
fn parse_toml_mcp_header(header: &str) -> Option<(String, u8)> {
    let rest: &str = header.strip_prefix(MCP_TOML_PREFIX)?.trim();
    if rest.is_empty() {
        return None;
    }
    let first: char = rest.chars().next()?;
    let (name, tail): (String, &str) = if first == '"' || first == '\'' {
        let mut end_idx: Option<usize> = None;
        let mut escaped: bool = false;
        for (byte_idx, ch) in rest.char_indices().skip(1) {
            if escaped {
                escaped = false;
            } else if first == '"' && ch == '\\' {
                escaped = true;
            } else if ch == first {
                end_idx = Some(byte_idx);
                break;
            }
        }
        let close_idx: usize = end_idx?;
        (
            unquote_toml_string(&rest[..=close_idx]),
            &rest[close_idx + 1..],
        )
    } else if let Some(dot_idx) = rest.find('.') {
        (rest[..dot_idx].trim().to_string(), &rest[dot_idx..])
    } else {
        (rest.to_string(), "")
    };
    if name.is_empty() {
        return None;
    }
    let mode: u8 = match tail.trim() {
        "" => 0,
        MCP_TOML_SUB_ENV => 1,
        MCP_TOML_SUB_HTTP_HEADERS => 2,
        MCP_TOML_SUB_ENV_HTTP_HEADERS => 3,
        _ => 4,
    };
    Some((name, mode))
}

/// Inserts a key name into `keys_out` and optionally records its expanded value in `vals_out`.
///
/// # Arguments
///
/// - `String` - Environment or header key name.
/// - `String` - Raw unquoted value string.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
/// - `&mut Vec<String>` - Redacted key name list.
/// - `&mut BTreeMap<String, String>` - Ephemeral expanded value map.
fn record_toml_kv(
    key: String,
    raw_val: String,
    ctx: &McpExpandContext<'_>,
    keys_out: &mut Vec<String>,
    vals_out: &mut BTreeMap<String, String>,
) {
    if key.is_empty() {
        return;
    }
    if !keys_out.contains(&key) {
        keys_out.push(key.clone());
    }
    if ctx.resolve_env_vars {
        let _: Option<String> = vals_out.insert(key, expand_mcp_value(&raw_val, ctx));
    }
}

/// Extracts `[mcp_servers.<name>]` entries from a TOML configuration file such as `~/.codex/config.toml`.
///
/// # Arguments
///
/// - `&str` - Raw TOML text.
/// - `&str` - Source configuration file path.
/// - `RuleScope` - Scope where the configuration file was discovered.
/// - `&McpExpandContext<'_>` - Placeholder expansion context.
///
/// # Returns
///
/// - `Vec<McpRawServer>` - Parsed MCP server records sorted deterministically by name.
fn parse_mcp_toml_document(
    raw: &str,
    source_path: &str,
    scope: RuleScope,
    ctx: &McpExpandContext<'_>,
) -> Vec<McpRawServer> {
    let mut drafts: BTreeMap<String, McpTomlDraft> = BTreeMap::new();
    let mut active: Option<(String, u8)> = None;
    let mut args_buf: String = String::new();
    let mut in_multiline_args: bool = false;
    for line in raw.lines() {
        let trimmed: &str = strip_toml_comment(line).trim();
        if trimmed.is_empty() {
            continue;
        }
        if in_multiline_args {
            args_buf.push(' ');
            args_buf.push_str(trimmed);
            if toml_array_is_closed(&args_buf) {
                if let Some((srv_name, 0)) = &active {
                    let draft: &mut McpTomlDraft = drafts.entry(srv_name.clone()).or_default();
                    draft.args = parse_toml_string_array(&args_buf, ctx);
                }
                args_buf.clear();
                in_multiline_args = false;
            }
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let header: &str = trimmed[1..trimmed.len() - 1].trim();
            active = parse_toml_mcp_header(header);
            if let Some((srv_name, mode)) = &active
                && *mode <= 3
            {
                let _: &mut McpTomlDraft = drafts.entry(srv_name.clone()).or_default();
            }
            continue;
        }
        let Some((srv_name, mode_ref)) = &active else {
            continue;
        };
        let mode: u8 = *mode_ref;
        if mode == 4 {
            continue;
        }
        let Some((k_raw, v_raw)) = trimmed.split_once('=') else {
            continue;
        };
        let key: String = unquote_toml_string(k_raw);
        let val: &str = v_raw.trim();
        let draft: &mut McpTomlDraft = drafts.entry(srv_name.clone()).or_default();
        if mode == 1 {
            record_toml_kv(
                key,
                unquote_toml_string(val),
                ctx,
                &mut draft.env_keys,
                &mut draft.env,
            );
            continue;
        }
        if mode == 2 {
            record_toml_kv(
                key,
                unquote_toml_string(val),
                ctx,
                &mut draft.header_keys,
                &mut draft.headers,
            );
            continue;
        }
        if mode == 3 {
            let env_var_name: String = unquote_toml_string(val);
            if !key.is_empty() && !draft.header_keys.contains(&key) {
                draft.header_keys.push(key.clone());
            }
            if ctx.resolve_env_vars
                && let Ok(env_val) = env::var(&env_var_name)
                && !key.is_empty()
            {
                let _: Option<String> = draft.headers.insert(key, env_val);
            }
            continue;
        }
        if key == MCP_CONFIG_KEY_COMMAND {
            draft.command = expand_mcp_value(&unquote_toml_string(val), ctx);
        } else if key == MCP_KEY_URL || key == MCP_KEY_SERVER_URL || key == MCP_KEY_HTTP_URL {
            draft.url = expand_mcp_value(&unquote_toml_string(val), ctx);
        } else if key == MCP_KEY_TYPE || key == MCP_KEY_TRANSPORT {
            draft.explicit_type = unquote_toml_string(val).to_ascii_lowercase();
        } else if (key == MCP_CONFIG_KEY_ENABLED && val == MCP_TOML_BOOL_FALSE)
            || (key == MCP_CONFIG_KEY_DISABLED && val == MCP_TOML_BOOL_TRUE)
        {
            draft.disabled = true;
        } else if key == MCP_CONFIG_KEY_ARGS && val.starts_with('[') {
            if toml_array_is_closed(val) {
                draft.args = parse_toml_string_array(val, ctx);
            } else {
                args_buf = val.to_string();
                in_multiline_args = true;
            }
        } else if key == MCP_KEY_ENV && val.starts_with('{') {
            for (ek, ev) in parse_toml_inline_table(val).into_iter() {
                record_toml_kv(ek, ev, ctx, &mut draft.env_keys, &mut draft.env);
            }
        } else if (key == MCP_KEY_HEADERS || key == MCP_KEY_HTTP_HEADERS) && val.starts_with('{') {
            for (hk, hv) in parse_toml_inline_table(val).into_iter() {
                record_toml_kv(hk, hv, ctx, &mut draft.header_keys, &mut draft.headers);
            }
        } else if key == MCP_KEY_BEARER_TOKEN_ENV_VAR {
            let env_var_name: String = unquote_toml_string(val);
            let auth_key: String = MCP_HEADER_AUTH.to_string();
            if !draft.header_keys.contains(&auth_key) {
                draft.header_keys.push(auth_key.clone());
            }
            if ctx.resolve_env_vars
                && let Ok(token) = env::var(&env_var_name)
                && !token.is_empty()
            {
                let _: Option<String> = draft
                    .headers
                    .insert(auth_key, format!("{MCP_BEARER_PREFIX}{token}"));
            }
        }
    }
    let mut out: Vec<McpRawServer> = Vec::with_capacity(drafts.len());
    for (name, mut draft) in drafts.into_iter() {
        let (transport, target): (String, String) =
            classify_mcp_transport(&draft.command, &draft.url, &draft.explicit_type);
        draft.env_keys.sort();
        draft.header_keys.sort();
        let mut server: DiscoveredMcpServer =
            DiscoveredMcpServer::new(name, scope, transport, target, source_path.to_string());
        let _: &mut DiscoveredMcpServer = server
            .set_args(draft.args)
            .set_env_keys(draft.env_keys)
            .set_header_keys(draft.header_keys)
            .set_disabled(draft.disabled);
        out.push(McpRawServer {
            discovered: server,
            env: draft.env,
            headers: draft.headers,
        });
    }
    out
}

/// Routes a natural-language or CJK/English query against Tier 0 skills, rules, and discovered MCP servers using [`SparseIndexRouter`] without loading Tier 1 bodies.
///
/// # Arguments
///
/// - `&ProgressiveContextState` - Progressive context state containing Tier 0 skills, rules, and MCP server descriptors.
/// - `&str` - User query or task cue in English or CJK.
/// - `usize` - Maximum number of top-ranked hits to return.
///
/// # Returns
///
/// - `Vec<SparseSearchHit>` - Ranked Tier 0 skill/rule IDs and `mcp:<name>` server hits ordered by descending overlap.
#[must_use]
pub(crate) fn route_tier0_for_query(
    state: &ProgressiveContextState,
    query: &str,
    top_k: usize,
) -> Vec<SparseSearchHit> {
    let trimmed_query: &str = query.trim();
    if top_k == 0
        || trimmed_query.is_empty()
        || (state.get_discovered().is_empty() && state.get_mcp_servers().is_empty())
    {
        return Vec::new();
    }
    let mut router: SparseIndexRouter = SparseIndexRouter::new();
    for meta in state.get_discovered().iter() {
        let globs_joined: String = meta.get_globs().join(" ");
        let doc_text: String = format!(
            "{} {} {} {} {}",
            meta.get_id(),
            meta.get_name(),
            meta.get_description(),
            meta.get_vendor().display_name(),
            globs_joined
        );
        router.upsert(meta.get_id(), &doc_text);
    }
    for server in state.get_mcp_servers().iter() {
        if server.get_disabled() {
            continue;
        }
        let mcp_id: String = format!("{TIER0_MCP_ID_PREFIX}{}", server.get_name());
        let args_joined: String = server.get_args().join(" ");
        let doc_text: String = format!(
            "{} {} {} {}",
            server.get_name(),
            server.get_transport(),
            server.get_command_or_url(),
            args_joined
        );
        router.upsert(&mcp_id, &doc_text);
    }
    router.query(trimmed_query, TIER0_ROUTE_MIN_OVERLAP, top_k)
}
