use super::*;

/// Splits a `--flag=value` argument into `("--flag", Some("value"))` when it starts with `--` and contains `=`.
///
/// # Arguments
///
/// - `&str` - Raw CLI argument token.
///
/// # Returns
///
/// - `(&str, Option<&str>)` - Flag key slice and optional inline value slice.
pub(crate) fn split_inline_flag(token: &str) -> (&str, Option<&str>) {
    if token.starts_with(FLAG_DOUBLE_DASH)
        && let Some((key, val)) = token.split_once('=')
    {
        return (key, Some(val));
    }
    (token, None)
}

/// Consumes the required value for `flag` either from an inline `=value` slice or from the next token in `tokens`.
///
/// # Arguments
///
/// - `&str` - Flag name used in diagnostics.
/// - `Option<&str>` - Optional inline value extracted from `--flag=value`.
/// - `&[String]` - Full argument slice.
/// - `&mut usize` - Mutable cursor pointing at the current flag index.
///
/// # Returns
///
/// - `Result<String, String>` - Extracted value string or missing-value diagnostic.
pub(crate) fn take_flag_value(
    flag: &str,
    inline: Option<&str>,
    tokens: &[String],
    cursor: &mut usize,
) -> Result<String, String> {
    if let Some(val) = inline {
        return Ok(val.to_string());
    }
    let next_idx: usize = *cursor + 1;
    match tokens.get(next_idx) {
        Some(val) => {
            *cursor = next_idx;
            Ok(val.clone())
        }
        None => Err(format!("{ERR_MISSING_FLAG_VALUE} `{flag}`")),
    }
}

/// Parses an entire CLI argument vector (excluding `argv[0]`) into a validated [`CliArgs`] structure.
///
/// # Arguments
///
/// - `Vec<String>` - Ordered CLI argument tokens excluding the executable name.
///
/// # Returns
///
/// - `Result<CliArgs, String>` - Parsed CLI options and command or actionable usage diagnostic.
pub(crate) fn parse_cli_args_vec(tokens: Vec<String>) -> Result<CliArgs, String> {
    let mut parsed: CliArgs = CliArgs::default();
    let mut rest: Vec<(String, bool)> = Vec::new();
    let mut prompt_flag: Option<String> = None;
    let mut show_help: bool = false;
    let mut show_version: bool = false;
    let mut literal_only: bool = false;
    let mut idx: usize = 0;
    while idx < tokens.len() {
        let raw: &str = tokens[idx].as_str();
        if literal_only {
            rest.push((raw.to_string(), true));
            idx += 1;
            continue;
        }
        if raw == FLAG_DOUBLE_DASH {
            literal_only = true;
            idx += 1;
            continue;
        }
        let (key, inline): (&str, Option<&str>) = split_inline_flag(raw);
        if key == FLAG_HELP_SHORT || key == FLAG_HELP_LONG {
            show_help = true;
        } else if key == FLAG_VERSION_SHORT || key == FLAG_VERSION_LONG {
            show_version = true;
        } else if key == FLAG_WORKSPACE_SHORT || key == FLAG_WORKSPACE_LONG {
            let val: String = take_flag_value(key, inline, &tokens, &mut idx)?;
            let _: &mut CliArgs = parsed.set_workspace(Some(PathBuf::from(val)));
        } else if key == FLAG_MODEL_SHORT || key == FLAG_MODEL_LONG {
            let val: String = take_flag_value(key, inline, &tokens, &mut idx)?;
            let _: &mut CliArgs = parsed.set_model(Some(val));
        } else if key == FLAG_MODE_LONG {
            let val: String = take_flag_value(key, inline, &tokens, &mut idx)?;
            let mode: PermissionMode = PermissionMode::from_str_loose(&val)
                .ok_or_else(|| format!("{ERR_INVALID_PERMISSION_MODE}: `{val}`"))?;
            let _: &mut CliArgs = parsed.set_permission_mode(Some(mode));
            if mode.is_yolo() {
                let _: &mut CliArgs = parsed.set_yolo(true);
            }
        } else if key == FLAG_YOLO_LONG {
            let _: &mut CliArgs = parsed
                .set_yolo(true)
                .set_permission_mode(Some(PermissionMode::Yolo));
        } else if key == FLAG_THREAD_LONG {
            let val: String = take_flag_value(key, inline, &tokens, &mut idx)?;
            let _: &mut CliArgs = parsed.set_thread_id(Some(val));
        } else if key == FLAG_CONTINUE_LONG {
            let _: &mut CliArgs = parsed.set_continue_session(true);
        } else if key == FLAG_NEW_LONG {
            let _: &mut CliArgs = parsed.set_new_session(true);
        } else if key == FLAG_CONFIG_DIR_LONG {
            let val: String = take_flag_value(key, inline, &tokens, &mut idx)?;
            let _: &mut CliArgs = parsed.set_config_dir(Some(PathBuf::from(val)));
        } else if key == FLAG_JSON_LONG {
            let _: &mut CliArgs = parsed.set_output_format(CliOutputFormat::Json);
        } else if key == FLAG_STREAM_JSON_LONG {
            let _: &mut CliArgs = parsed.set_output_format(CliOutputFormat::StreamJson);
        } else if key == FLAG_NON_INTERACTIVE_LONG {
            let _: &mut CliArgs = parsed.set_non_interactive(true);
        } else if key == FLAG_NO_COLOR_LONG {
            let _: &mut CliArgs = parsed.set_no_color(true);
        } else if key == FLAG_QUIET_LONG {
            let _: &mut CliArgs = parsed.set_quiet(true);
        } else if key == FLAG_VERBOSE_LONG {
            let _: &mut CliArgs = parsed.set_verbose(true);
        } else if key == FLAG_CONFIRM_LONG {
            let _: &mut CliArgs = parsed.set_confirm(true);
        } else if key == FLAG_PROMPT_SHORT || key == FLAG_PROMPT_LONG {
            let val: String = take_flag_value(key, inline, &tokens, &mut idx)?;
            prompt_flag = Some(val);
        } else {
            rest.push((raw.to_string(), false));
        }
        idx += 1;
    }
    if show_help {
        let _: &mut CliArgs = parsed.set_command(CliCommand::Help);
        return Ok(parsed);
    }
    if show_version {
        let _: &mut CliArgs = parsed.set_command(CliCommand::Version);
        return Ok(parsed);
    }
    if let Some(raw_prompt) = prompt_flag {
        if !rest.is_empty() {
            let unexpected: &str = rest[0].0.as_str();
            return Err(format!("{ERR_UNKNOWN_FLAG} `{unexpected}`"));
        }
        let cmd: CliCommand = if raw_prompt.trim() == "-" {
            CliCommand::Run {
                prompt: None,
                stdin: true,
            }
        } else {
            CliCommand::Run {
                prompt: Some(raw_prompt),
                stdin: false,
            }
        };
        let _: &mut CliArgs = parsed.set_command(cmd);
        return Ok(parsed);
    }
    let command: CliCommand = parse_command_tokens(&rest)?;
    let _: &mut CliArgs = parsed.set_command(command);
    Ok(parsed)
}

/// Dispatches non-global tokens into the matching [`CliCommand`] variant.
///
/// # Arguments
///
/// - `&[(String, bool)]` - Remaining `(token, is_literal)` pairs after global flags were extracted.
///
/// # Returns
///
/// - `Result<CliCommand, String>` - Parsed command or usage error.
pub(crate) fn parse_command_tokens(rest: &[(String, bool)]) -> Result<CliCommand, String> {
    let Some((first, is_literal)) = rest.first() else {
        return Ok(CliCommand::Chat);
    };
    let tail: Vec<String> = rest[1..]
        .iter()
        .map(|(tok, _): &(String, bool)| tok.clone())
        .collect();
    if *is_literal {
        let all_words: Vec<String> = rest
            .iter()
            .map(|(tok, _): &(String, bool)| tok.clone())
            .collect();
        return Ok(CliCommand::Run {
            prompt: Some(all_words.join(" ")),
            stdin: false,
        });
    }
    if first.starts_with('-') {
        return Err(format!("{ERR_UNKNOWN_FLAG} `{first}`"));
    }
    let head: &str = first.as_str();
    if head == CMD_CHAT {
        reject_extra_tokens(&tail)?;
        Ok(CliCommand::Chat)
    } else if head == CMD_RUN {
        parse_run_cmd(&tail)
    } else if head == CMD_HOST {
        parse_host_cmd(&tail)
    } else if head == CMD_THREADS {
        Ok(CliCommand::Threads(parse_threads_sub(&tail)?))
    } else if head == CMD_MODELS {
        Ok(CliCommand::Models(parse_models_sub(&tail)?))
    } else if head == CMD_PEERS {
        Ok(CliCommand::Peers(parse_peers_sub(&tail)?))
    } else if head == CMD_APPROVALS {
        Ok(CliCommand::Approvals(parse_approvals_sub(&tail)?))
    } else if head == CMD_SANDBOX {
        Ok(CliCommand::Sandbox(parse_sandbox_sub(&tail)?))
    } else if head == CMD_PLUGINS {
        Ok(CliCommand::Plugins(parse_plugins_sub(&tail)?))
    } else if head == CMD_MCP {
        Ok(CliCommand::Mcp(parse_mcp_sub(&tail)?))
    } else if head == CMD_STATUS {
        reject_extra_tokens(&tail)?;
        Ok(CliCommand::Status)
    } else if head == CMD_VERSION {
        reject_extra_tokens(&tail)?;
        Ok(CliCommand::Version)
    } else if head == CMD_HELP_SUB {
        reject_extra_tokens(&tail)?;
        Ok(CliCommand::Help)
    } else {
        let mut words: Vec<String> = Vec::with_capacity(rest.len());
        for (tok, lit) in rest.iter() {
            if !lit && tok.starts_with('-') {
                return Err(format!("{ERR_UNKNOWN_FLAG} `{tok}`"));
            }
            words.push(tok.clone());
        }
        Ok(CliCommand::Run {
            prompt: Some(words.join(" ")),
            stdin: false,
        })
    }
}

/// Rejects unexpected trailing tokens on zero-argument commands.
///
/// # Arguments
///
/// - `&[String]` - Trailing argument tokens.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when empty or usage diagnostic.
pub(crate) fn reject_extra_tokens(tail: &[String]) -> Result<(), String> {
    if let Some(extra) = tail.first() {
        return Err(format!("{ERR_UNKNOWN_FLAG} `{extra}`"));
    }
    Ok(())
}

/// Parses `run [<prompt> | --stdin | -]`.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `run`.
///
/// # Returns
///
/// - `Result<CliCommand, String>` - Constructed [`CliCommand::Run`] or error.
pub(crate) fn parse_run_cmd(tail: &[String]) -> Result<CliCommand, String> {
    let mut stdin: bool = false;
    let mut parts: Vec<String> = Vec::new();
    for tok in tail.iter() {
        if tok == FLAG_STDIN_LONG || tok == "-" {
            stdin = true;
        } else if tok.starts_with('-') {
            return Err(format!("{ERR_UNKNOWN_FLAG} `{tok}`"));
        } else {
            parts.push(tok.clone());
        }
    }
    let prompt: Option<String> = if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    };
    if prompt.is_none() && !stdin {
        stdin = true;
    }
    Ok(CliCommand::Run { prompt, stdin })
}

/// Parses `host [--bind <addr>] [--token <tok>] [--qr]`.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `host`.
///
/// # Returns
///
/// - `Result<CliCommand, String>` - Constructed [`CliCommand::Host`] or error.
pub(crate) fn parse_host_cmd(tail: &[String]) -> Result<CliCommand, String> {
    let mut bind_addr: Option<String> = None;
    let mut token: Option<String> = None;
    let mut show_qr: bool = false;
    let mut idx: usize = 0;
    while idx < tail.len() {
        let raw: &str = tail[idx].as_str();
        let (key, inline): (&str, Option<&str>) = split_inline_flag(raw);
        if key == FLAG_BIND_SHORT || key == FLAG_BIND_LONG {
            bind_addr = Some(take_flag_value(key, inline, tail, &mut idx)?);
        } else if key == FLAG_TOKEN_SHORT || key == FLAG_TOKEN_LONG {
            token = Some(take_flag_value(key, inline, tail, &mut idx)?);
        } else if key == FLAG_QR_LONG || key == FLAG_SHOW_QR_LONG {
            show_qr = true;
        } else if raw.starts_with('-') {
            return Err(format!("{ERR_UNKNOWN_FLAG} `{raw}`"));
        } else if bind_addr.is_none() {
            bind_addr = Some(raw.to_string());
        } else if token.is_none() {
            token = Some(raw.to_string());
        } else {
            return Err(format!("{ERR_UNKNOWN_FLAG} `{raw}`"));
        }
        idx += 1;
    }
    Ok(CliCommand::Host {
        bind_addr,
        token,
        show_qr,
    })
}

/// Parses `threads <list|show|new|delete|export>` subcommands.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `threads`.
///
/// # Returns
///
/// - `Result<ThreadsSubcommand, String>` - Parsed subcommand or usage diagnostic.
pub(crate) fn parse_threads_sub(tail: &[String]) -> Result<ThreadsSubcommand, String> {
    let Some(sub) = tail.first() else {
        return Ok(ThreadsSubcommand::List);
    };
    let rest: &[String] = &tail[1..];
    match sub.as_str() {
        SUB_LIST => {
            reject_extra_tokens(rest)?;
            Ok(ThreadsSubcommand::List)
        }
        SUB_SHOW => {
            let tid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_THREADS_SHOW_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(ThreadsSubcommand::Show { thread_id: tid })
        }
        SUB_NEW => {
            let mut title_parts: Vec<String> = Vec::new();
            let mut idx: usize = 0;
            while idx < rest.len() {
                let raw: &str = rest[idx].as_str();
                let (key, inline): (&str, Option<&str>) = split_inline_flag(raw);
                if key == FLAG_TITLE_LONG {
                    title_parts.push(take_flag_value(key, inline, rest, &mut idx)?);
                } else if raw.starts_with('-') {
                    return Err(format!("{ERR_UNKNOWN_FLAG} `{raw}`"));
                } else {
                    title_parts.push(raw.to_string());
                }
                idx += 1;
            }
            let title: Option<String> = if title_parts.is_empty() {
                None
            } else {
                Some(title_parts.join(" "))
            };
            Ok(ThreadsSubcommand::New { title })
        }
        SUB_DELETE => {
            let tid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_THREADS_DELETE_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(ThreadsSubcommand::Delete { thread_id: tid })
        }
        SUB_EXPORT => {
            let mut thread_id: Option<String> = None;
            let mut format: String = DEFAULT_EXPORT_FORMAT.to_string();
            let mut idx: usize = 0;
            while idx < rest.len() {
                let raw: &str = rest[idx].as_str();
                let (key, inline): (&str, Option<&str>) = split_inline_flag(raw);
                if key == FLAG_FORMAT_SHORT || key == FLAG_FORMAT_LONG {
                    format = take_flag_value(key, inline, rest, &mut idx)?;
                } else if raw.starts_with('-') {
                    return Err(format!("{ERR_UNKNOWN_FLAG} `{raw}`"));
                } else if thread_id.is_none() {
                    thread_id = Some(raw.to_string());
                } else {
                    return Err(format!("{ERR_UNKNOWN_FLAG} `{raw}`"));
                }
                idx += 1;
            }
            Ok(ThreadsSubcommand::Export { thread_id, format })
        }
        other => Err(format!("{ERR_UNKNOWN_FLAG} `{other}`")),
    }
}

/// Parses `models <list|use|use-remote|add|remove|refresh-remote>` subcommands.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `models`.
///
/// # Returns
///
/// - `Result<ModelsSubcommand, String>` - Parsed subcommand or usage diagnostic.
pub(crate) fn parse_models_sub(tail: &[String]) -> Result<ModelsSubcommand, String> {
    let Some(sub) = tail.first() else {
        return Ok(ModelsSubcommand::List);
    };
    let rest: &[String] = &tail[1..];
    match sub.as_str() {
        SUB_LIST => {
            reject_extra_tokens(rest)?;
            Ok(ModelsSubcommand::List)
        }
        SUB_USE => {
            let pid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_MODELS_USE_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(ModelsSubcommand::Use { profile_id: pid })
        }
        SUB_USE_REMOTE => {
            if rest.len() < 2 {
                return Err(ERR_MODELS_USE_REMOTE_USAGE.to_string());
            }
            reject_extra_tokens(&rest[2..])?;
            Ok(ModelsSubcommand::UseRemote {
                peer_id: rest[0].clone(),
                profile_id: rest[1].clone(),
            })
        }
        SUB_ADD => parse_models_add_args(rest),
        SUB_REMOVE => {
            let pid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_MODELS_REMOVE_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(ModelsSubcommand::Remove { profile_id: pid })
        }
        SUB_REFRESH_REMOTE => {
            reject_extra_tokens(rest)?;
            Ok(ModelsSubcommand::RefreshRemote)
        }
        other => Err(format!("{ERR_UNKNOWN_FLAG} `{other}`")),
    }
}

/// Parses positional and named arguments for `models add`.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `models add`.
///
/// # Returns
///
/// - `Result<ModelsSubcommand, String>` - Populated [`ModelsSubcommand::Add`] or usage diagnostic.
pub(crate) fn parse_models_add_args(rest: &[String]) -> Result<ModelsSubcommand, String> {
    let mut base_url: Option<String> = None;
    let mut model_id: Option<String> = None;
    let mut api_key: Option<String> = None;
    let mut wire_api: Option<String> = None;
    let mut idx: usize = 0;
    while idx < rest.len() {
        let raw: &str = rest[idx].as_str();
        let (key, inline): (&str, Option<&str>) = split_inline_flag(raw);
        if key == FLAG_BASE_URL_LONG {
            base_url = Some(take_flag_value(key, inline, rest, &mut idx)?);
        } else if key == FLAG_MODEL_ID_LONG {
            model_id = Some(take_flag_value(key, inline, rest, &mut idx)?);
        } else if key == FLAG_API_KEY_LONG {
            api_key = Some(take_flag_value(key, inline, rest, &mut idx)?);
        } else if key == FLAG_WIRE_API_LONG {
            wire_api = Some(take_flag_value(key, inline, rest, &mut idx)?);
        } else if raw.starts_with('-') {
            return Err(format!("{ERR_UNKNOWN_FLAG} `{raw}`"));
        } else if base_url.is_none() {
            base_url = Some(raw.to_string());
        } else if model_id.is_none() {
            model_id = Some(raw.to_string());
        } else if api_key.is_none() {
            api_key = Some(raw.to_string());
        } else if wire_api.is_none() {
            wire_api = Some(raw.to_string());
        } else {
            return Err(format!("{ERR_UNKNOWN_FLAG} `{raw}`"));
        }
        idx += 1;
    }
    let resolved_url: String = base_url.ok_or_else(|| ERR_MODELS_ADD_USAGE.to_string())?;
    let resolved_model: String = model_id.ok_or_else(|| ERR_MODELS_ADD_USAGE.to_string())?;
    Ok(ModelsSubcommand::Add {
        base_url: resolved_url,
        model_id: resolved_model,
        api_key: api_key.unwrap_or_default(),
        wire_api,
    })
}

/// Parses `peers <list|pair|connect|disconnect|models|revoke-lease>` subcommands.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `peers`.
///
/// # Returns
///
/// - `Result<PeersSubcommand, String>` - Parsed subcommand or usage diagnostic.
pub(crate) fn parse_peers_sub(tail: &[String]) -> Result<PeersSubcommand, String> {
    let Some(sub) = tail.first() else {
        return Ok(PeersSubcommand::List);
    };
    let rest: &[String] = &tail[1..];
    match sub.as_str() {
        SUB_LIST => {
            reject_extra_tokens(rest)?;
            Ok(PeersSubcommand::List)
        }
        SUB_PAIR => {
            let uri: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_PEERS_PAIR_MISSING_URI.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(PeersSubcommand::Pair { uri })
        }
        SUB_CONNECT => {
            let pid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_PEERS_CONNECT_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(PeersSubcommand::Connect { peer_id: pid })
        }
        SUB_DISCONNECT => {
            reject_extra_tokens(rest)?;
            Ok(PeersSubcommand::Disconnect)
        }
        SUB_MODELS => {
            let peer_id: Option<String> = rest.first().cloned();
            if rest.len() > 1 {
                reject_extra_tokens(&rest[1..])?;
            }
            Ok(PeersSubcommand::Models { peer_id })
        }
        SUB_REVOKE_LEASE => {
            reject_extra_tokens(rest)?;
            Ok(PeersSubcommand::RevokeLease)
        }
        other => Err(format!("{ERR_UNKNOWN_FLAG} `{other}`")),
    }
}

/// Parses `approvals <list|approve|deny>` subcommands.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `approvals`.
///
/// # Returns
///
/// - `Result<ApprovalsSubcommand, String>` - Parsed subcommand or usage diagnostic.
pub(crate) fn parse_approvals_sub(tail: &[String]) -> Result<ApprovalsSubcommand, String> {
    let Some(sub) = tail.first() else {
        return Ok(ApprovalsSubcommand::List);
    };
    let rest: &[String] = &tail[1..];
    match sub.as_str() {
        SUB_LIST => {
            reject_extra_tokens(rest)?;
            Ok(ApprovalsSubcommand::List)
        }
        SUB_APPROVE => {
            let mut approval_id: Option<String> = None;
            let mut bypass_sandbox: bool = false;
            for tok in rest.iter() {
                if tok == FLAG_BYPASS_SANDBOX_LONG {
                    bypass_sandbox = true;
                } else if tok.starts_with('-') {
                    return Err(format!("{ERR_UNKNOWN_FLAG} `{tok}`"));
                } else if approval_id.is_none() {
                    approval_id = Some(tok.clone());
                } else {
                    return Err(format!("{ERR_UNKNOWN_FLAG} `{tok}`"));
                }
            }
            let resolved_id: String =
                approval_id.ok_or_else(|| ERR_APPROVALS_APPROVE_MISSING_ID.to_string())?;
            Ok(ApprovalsSubcommand::Approve {
                approval_id: resolved_id,
                bypass_sandbox,
            })
        }
        SUB_DENY => {
            let aid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_APPROVALS_DENY_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(ApprovalsSubcommand::Deny { approval_id: aid })
        }
        other => Err(format!("{ERR_UNKNOWN_FLAG} `{other}`")),
    }
}

/// Parses `sandbox <status|set>` subcommands.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `sandbox`.
///
/// # Returns
///
/// - `Result<SandboxSubcommand, String>` - Parsed subcommand or usage diagnostic.
pub(crate) fn parse_sandbox_sub(tail: &[String]) -> Result<SandboxSubcommand, String> {
    let Some(sub) = tail.first() else {
        return Ok(SandboxSubcommand::Status);
    };
    let rest: &[String] = &tail[1..];
    match sub.as_str() {
        SUB_STATUS => {
            reject_extra_tokens(rest)?;
            Ok(SandboxSubcommand::Status)
        }
        SUB_SET => {
            let mode: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_SANDBOX_SET_MISSING_MODE.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(SandboxSubcommand::Set { mode })
        }
        other => Err(format!("{ERR_UNKNOWN_FLAG} `{other}`")),
    }
}

/// Parses `plugins <list|enable|disable>` subcommands.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `plugins`.
///
/// # Returns
///
/// - `Result<PluginsSubcommand, String>` - Parsed subcommand or usage diagnostic.
pub(crate) fn parse_plugins_sub(tail: &[String]) -> Result<PluginsSubcommand, String> {
    let Some(sub) = tail.first() else {
        return Ok(PluginsSubcommand::List);
    };
    let rest: &[String] = &tail[1..];
    match sub.as_str() {
        SUB_LIST => {
            reject_extra_tokens(rest)?;
            Ok(PluginsSubcommand::List)
        }
        SUB_ENABLE => {
            let pid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_PLUGINS_ENABLE_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(PluginsSubcommand::Enable { plugin_id: pid })
        }
        SUB_DISABLE => {
            let pid: String = rest
                .first()
                .cloned()
                .ok_or_else(|| ERR_PLUGINS_DISABLE_MISSING_ID.to_string())?;
            reject_extra_tokens(&rest[1..])?;
            Ok(PluginsSubcommand::Disable { plugin_id: pid })
        }
        other => Err(format!("{ERR_UNKNOWN_FLAG} `{other}`")),
    }
}

/// Parses `mcp <list|status>` subcommands.
///
/// # Arguments
///
/// - `&[String]` - Arguments following `mcp`.
///
/// # Returns
///
/// - `Result<McpSubcommand, String>` - Parsed subcommand or usage diagnostic.
pub(crate) fn parse_mcp_sub(tail: &[String]) -> Result<McpSubcommand, String> {
    let Some(sub) = tail.first() else {
        return Ok(McpSubcommand::Status);
    };
    let rest: &[String] = &tail[1..];
    match sub.as_str() {
        SUB_LIST => {
            reject_extra_tokens(rest)?;
            Ok(McpSubcommand::List)
        }
        SUB_STATUS => {
            reject_extra_tokens(rest)?;
            Ok(McpSubcommand::Status)
        }
        other => Err(format!("{ERR_UNKNOWN_FLAG} `{other}`")),
    }
}
