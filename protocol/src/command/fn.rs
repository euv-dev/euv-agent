use super::*;

/// Parses user input into a typed [`AgentCommand`] supporting mainstream slash commands and `!<cmd>` shell shortcuts.
///
/// # Arguments
///
/// - `&str` - Raw composer or CLI input text.
///
/// # Returns
///
/// - `Result<AgentCommand, String>` - Parsed command or actionable syntax error.
pub(crate) fn parse_agent_command(raw: &str) -> Result<AgentCommand, String> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return Ok(AgentCommand::Prompt(String::new()));
    }
    if let Some(shell_cmd) = trimmed.strip_prefix('!') {
        let cmd_clean: &str = shell_cmd.trim();
        if cmd_clean.is_empty() {
            return Err(ERR_CMD_MISSING_ARG.to_string());
        }
        return Ok(AgentCommand::ExecShell(cmd_clean.to_string()));
    }
    if !trimmed.starts_with('/') {
        return Ok(AgentCommand::Prompt(trimmed.to_string()));
    }
    let mut parts: SplitWhitespace<'_> = trimmed.split_whitespace();
    let head_raw: &str = parts.next().unwrap_or("");
    let head: String = head_raw.to_ascii_lowercase();
    let rest: &str = trimmed.get(head_raw.len()..).unwrap_or("").trim();
    match head.as_str() {
        CMD_YOLO => {
            if rest.is_empty() {
                return Ok(AgentCommand::Yolo(None));
            }
            let lower_arg: String = rest.to_ascii_lowercase();
            match lower_arg.as_str() {
                BOOL_WORD_ON | BOOL_WORD_TRUE | BOOL_WORD_ENABLE => {
                    Ok(AgentCommand::Yolo(Some(true)))
                }
                BOOL_WORD_OFF | BOOL_WORD_FALSE | BOOL_WORD_DISABLE => {
                    Ok(AgentCommand::Yolo(Some(false)))
                }
                _ => Err(ERR_CMD_INVALID_YOLO_ARG.to_string()),
            }
        }
        CMD_PERMISSIONS | CMD_PERMISSION | CMD_MODE => {
            if rest.is_empty() {
                return Ok(AgentCommand::Permissions(None));
            }
            let Some(mode) = PermissionMode::from_str_loose(rest) else {
                return Err(ERR_CMD_INVALID_PERM.to_string());
            };
            Ok(AgentCommand::Permissions(Some(mode)))
        }
        CMD_ASK => Ok(AgentCommand::Permissions(Some(PermissionMode::AskAlways))),
        CMD_AUTO => Ok(AgentCommand::Permissions(Some(PermissionMode::AutoSafe))),
        CMD_PLAN => Ok(AgentCommand::Plan),
        CMD_MODEL => {
            if rest.is_empty() {
                return Ok(AgentCommand::Model(None));
            }
            let mut m_tokens: SplitWhitespace<'_> = rest.split_whitespace();
            let first: &str = m_tokens.next().unwrap_or("");
            if first.eq_ignore_ascii_case(SUBCMD_SET) {
                let Some(base_url) = m_tokens.next() else {
                    return Err(ERR_CMD_MISSING_ARG.to_string());
                };
                let Some(model_id) = m_tokens.next() else {
                    return Err(ERR_CMD_MISSING_ARG.to_string());
                };
                let api_key: String = m_tokens
                    .next()
                    .map(|val: &str| {
                        if val == "-" {
                            String::new()
                        } else {
                            val.to_string()
                        }
                    })
                    .unwrap_or_default();
                let wire_api: ProviderWireApi = m_tokens
                    .next()
                    .map(ProviderWireApi::from_str_loose)
                    .unwrap_or(ProviderWireApi::OpenAiChat);
                return Ok(AgentCommand::ConfigureModel {
                    base_url: base_url.to_string(),
                    model_id: model_id.to_string(),
                    api_key,
                    wire_api,
                });
            }
            Ok(AgentCommand::Model(Some(rest.to_string())))
        }
        CMD_MODELS => Ok(AgentCommand::Models),
        CMD_EFFORT => Ok(AgentCommand::Effort(if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        })),
        CMD_HARNESS => {
            if rest.is_empty() {
                return Ok(AgentCommand::Harness(None));
            }
            let Some(kind) = AgentHarnessKind::from_str_loose(rest) else {
                return Err(ERR_CMD_INVALID_HARNESS.to_string());
            };
            Ok(AgentCommand::Harness(Some(kind)))
        }
        CMD_COMPACT => Ok(AgentCommand::Compact(if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        })),
        CMD_CHARTER | CMD_COORD => Ok(AgentCommand::Charter(if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        })),
        CMD_CLEAR | CMD_RESET | CMD_NEW => Ok(AgentCommand::Clear),
        CMD_STATUS | CMD_CONTEXT | CMD_COST | CMD_USAGE => Ok(AgentCommand::Status),
        CMD_DIFF => Ok(AgentCommand::Diff(if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        })),
        CMD_CLONE => {
            let mut tokens: SplitWhitespace<'_> = rest.split_whitespace();
            let Some(url) = tokens.next() else {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            };
            let target_dir: Option<String> = tokens.next().map(|val: &str| val.to_string());
            Ok(AgentCommand::CloneRepo {
                url: url.to_string(),
                target_dir,
            })
        }
        CMD_LS | CMD_TREE => Ok(AgentCommand::ListDir(if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        })),
        CMD_READ | CMD_OPEN | CMD_PREVIEW => {
            if rest.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(AgentCommand::ReadFile(rest.to_string()))
        }
        CMD_EDIT => {
            let Some((path_part, content_part)) = rest.split_once(' ') else {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            };
            Ok(AgentCommand::EditFile {
                path: path_part.trim().to_string(),
                content: content_part.to_string(),
            })
        }
        CMD_EXEC | CMD_RUN => {
            if rest.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(AgentCommand::ExecShell(rest.to_string()))
        }
        CMD_GIT => {
            if rest.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(AgentCommand::Git(rest.to_string()))
        }
        CMD_SEARCH => {
            if rest.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(AgentCommand::Search(rest.to_string()))
        }
        CMD_RULES | CMD_MEMORY => Ok(AgentCommand::Rules),
        CMD_SKILLS => Ok(AgentCommand::Skills),
        CMD_MCP => Ok(AgentCommand::Mcp),
        CMD_SKILL => {
            let mut tokens: SplitWhitespace<'_> = rest.split_whitespace();
            let Some(verb) = tokens.next() else {
                return Err(ERR_CMD_INVALID_SKILL_OP.to_string());
            };
            let Some(target) = tokens.next() else {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            };
            let lower_verb: String = verb.to_ascii_lowercase();
            if lower_verb == SUBCMD_LOAD {
                Ok(AgentCommand::LoadSkill(target.to_string()))
            } else if lower_verb == SUBCMD_UNLOAD {
                Ok(AgentCommand::UnloadSkill(target.to_string()))
            } else {
                Err(ERR_CMD_INVALID_SKILL_OP.to_string())
            }
        }
        CMD_RELOAD => Ok(AgentCommand::ReloadRules),
        CMD_SWARM => parse_swarm_subcommand(rest).map(AgentCommand::Swarm),
        CMD_CONNECT => {
            let mut tokens: SplitWhitespace<'_> = rest.split_whitespace();
            let Some(endpoint) = tokens.next() else {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            };
            let token: Option<String> = tokens.next().map(|val: &str| val.to_string());
            Ok(AgentCommand::ConnectPeer {
                endpoint: endpoint.to_string(),
                token,
            })
        }
        CMD_DISCONNECT => Ok(AgentCommand::DisconnectPeer),
        CMD_HOST => {
            let mut tokens: SplitWhitespace<'_> = rest.split_whitespace();
            let bind_addr: Option<String> = tokens.next().map(|val: &str| val.to_string());
            let token: Option<String> = tokens.next().map(|val: &str| val.to_string());
            Ok(AgentCommand::HostPeer { bind_addr, token })
        }
        CMD_PEERS | CMD_SYNC => Ok(AgentCommand::Peers),
        CMD_SETTINGS => Ok(AgentCommand::Settings),
        CMD_THEME => Ok(AgentCommand::Theme(if rest.is_empty() {
            None
        } else {
            Some(rest.to_string())
        })),
        CMD_HELP => Ok(AgentCommand::Help),
        _ => Err(ERR_CMD_UNKNOWN.to_string()),
    }
}

/// Parses arguments following `/swarm` into a typed [`SwarmCommand`].
///
/// # Arguments
///
/// - `&str` - Trimmed substring following `/swarm`.
///
/// # Returns
///
/// - `Result<SwarmCommand, String>` - Parsed swarm command or syntax error.
fn parse_swarm_subcommand(rest: &str) -> Result<SwarmCommand, String> {
    if rest.is_empty() {
        return Ok(SwarmCommand::Status);
    }
    let mut tokens: SplitWhitespace<'_> = rest.split_whitespace();
    let sub_raw: &str = tokens.next().unwrap_or("");
    let sub: String = sub_raw.to_ascii_lowercase();
    let tail: &str = rest.get(sub_raw.len()..).unwrap_or("").trim();
    match sub.as_str() {
        SWARM_SUB_STATUS => Ok(SwarmCommand::Status),
        SWARM_SUB_MODELS => Ok(SwarmCommand::Models),
        SWARM_SUB_TITLE => {
            if tail.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(SwarmCommand::Title(tail.to_string()))
        }
        SWARM_SUB_KILL => {
            if tail.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(SwarmCommand::Kill(tail.to_string()))
        }
        SWARM_SUB_POST => {
            if tail.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(SwarmCommand::Post {
                sender: SWARM_COORDINATOR_NAME.to_string(),
                message: tail.to_string(),
            })
        }
        SWARM_SUB_ADD => parse_swarm_add_args(tail),
        _ => Err(ERR_CMD_INVALID_SWARM.to_string()),
    }
}

/// Parses `/swarm add <name> [--workspace ...] [--count N] [--tasks a,b] [--fork m] [--brief ...]` arguments.
///
/// # Arguments
///
/// - `&str` - Argument slice following `/swarm add`.
///
/// # Returns
///
/// - `Result<SwarmCommand, String>` - Constructed `SwarmCommand::Add` or syntax error.
fn parse_swarm_add_args(tail: &str) -> Result<SwarmCommand, String> {
    let words: Vec<&str> = tail.split_whitespace().collect();
    let Some(name) = words.first() else {
        return Err(ERR_CMD_MISSING_ARG.to_string());
    };
    let mut workspace: SwarmWorkspaceMode = SwarmWorkspaceMode::Inherit;
    let mut count: usize = 1;
    let mut tasks: Vec<String> = Vec::new();
    let mut fork: Option<String> = None;
    let mut brief_tokens: Vec<&str> = Vec::new();
    let mut idx: usize = 1;
    while idx < words.len() {
        let word: &str = words[idx];
        if word == SWARM_FLAG_WORKSPACE {
            let Some(val) = words.get(idx + 1) else {
                return Err(ERR_CMD_INVALID_SWARM.to_string());
            };
            let Some(parsed_ws) = SwarmWorkspaceMode::from_str_loose(val) else {
                return Err(ERR_CMD_INVALID_SWARM.to_string());
            };
            workspace = parsed_ws;
            idx += 2;
        } else if word == SWARM_FLAG_COUNT {
            let Some(val) = words.get(idx + 1) else {
                return Err(ERR_CMD_INVALID_SWARM.to_string());
            };
            let Ok(parsed_n) = val.parse::<usize>() else {
                return Err(ERR_CMD_INVALID_SWARM.to_string());
            };
            count = parsed_n.max(1);
            idx += 2;
        } else if word == SWARM_FLAG_TASKS {
            let Some(val) = words.get(idx + 1) else {
                return Err(ERR_CMD_INVALID_SWARM.to_string());
            };
            tasks = val
                .split(',')
                .map(|part: &str| part.trim().to_string())
                .filter(|part: &String| !part.is_empty())
                .collect();
            idx += 2;
        } else if word == SWARM_FLAG_FORK {
            let Some(val) = words.get(idx + 1) else {
                return Err(ERR_CMD_INVALID_SWARM.to_string());
            };
            fork = Some((*val).to_string());
            idx += 2;
        } else if word == SWARM_FLAG_BRIEF {
            let rest_brief: &[&str] = words.get(idx + 1..).unwrap_or(&[]);
            brief_tokens.extend_from_slice(rest_brief);
            break;
        } else {
            brief_tokens.push(word);
            idx += 1;
        }
    }
    let brief: String = brief_tokens.join(" ").trim().to_string();
    if brief.is_empty() {
        return Err(ERR_CMD_MISSING_ARG.to_string());
    }
    Ok(SwarmCommand::Add {
        name: (*name).to_string(),
        workspace,
        brief,
        count,
        tasks,
        fork,
    })
}

/// Builds the full discoverable command catalog displayed in the Command Palette and help view.
///
/// # Returns
///
/// - `Vec<CommandCatalogItem>` - Ordered mainstream slash command descriptors.
#[must_use]
pub(crate) fn default_command_catalog() -> Vec<CommandCatalogItem> {
    vec![
        CommandCatalogItem::new(
            CMD_YOLO.to_string(),
            vec![
                FLAG_YOLO.to_string(),
                FLAG_CLAUDE_DANGEROUS_SKIP.to_string(),
            ],
            format!("{CMD_YOLO} [on|off]"),
            PERM_LABEL_YOLO.to_string(),
            CAT_EXECUTION.to_string(),
            vec![
                HARNESS_LABEL_CLAUDE.to_string(),
                HARNESS_LABEL_CODEX.to_string(),
                HARNESS_LABEL_GEMINI.to_string(),
                HARNESS_LABEL_AGY.to_string(),
            ],
        ),
        CommandCatalogItem::new(
            CMD_MODE.to_string(),
            vec![
                CMD_PERMISSIONS.to_string(),
                CMD_PLAN.to_string(),
                CMD_ASK.to_string(),
                CMD_AUTO.to_string(),
            ],
            format!("{CMD_MODE} [ask|plan|accept-edits|auto|yolo]"),
            PERM_LABEL_ASK_ALWAYS.to_string(),
            CAT_EXECUTION.to_string(),
            vec![
                HARNESS_LABEL_CLAUDE.to_string(),
                HARNESS_LABEL_CODEX.to_string(),
                HARNESS_LABEL_GEMINI.to_string(),
            ],
        ),
        CommandCatalogItem::new(
            CMD_HARNESS.to_string(),
            vec![CMD_MODEL.to_string(), CMD_EFFORT.to_string()],
            format!("{CMD_HARNESS} [native|claude|codex|gemini|agy|opencode]"),
            HARNESS_LABEL_NATIVE.to_string(),
            CAT_EXECUTION.to_string(),
            vec![
                HARNESS_LABEL_CLAUDE.to_string(),
                HARNESS_LABEL_CODEX.to_string(),
                HARNESS_LABEL_AGY.to_string(),
            ],
        ),
        CommandCatalogItem::new(
            CMD_CLONE.to_string(),
            vec![CMD_GIT.to_string()],
            format!("{CMD_CLONE} <url> [dir]"),
            CAT_WORKSPACE.to_string(),
            CAT_WORKSPACE.to_string(),
            vec![HARNESS_LABEL_NATIVE.to_string()],
        ),
        CommandCatalogItem::new(
            CMD_TREE.to_string(),
            vec![
                CMD_LS.to_string(),
                CMD_READ.to_string(),
                CMD_EDIT.to_string(),
            ],
            format!("{CMD_TREE} [path]"),
            CAT_WORKSPACE.to_string(),
            CAT_WORKSPACE.to_string(),
            vec![HARNESS_LABEL_NATIVE.to_string()],
        ),
        CommandCatalogItem::new(
            CMD_EXEC.to_string(),
            vec![CMD_DIFF.to_string(), CMD_SEARCH.to_string()],
            format!("{CMD_EXEC} <shell-command>"),
            CAT_EXECUTION.to_string(),
            CAT_WORKSPACE.to_string(),
            vec![
                HARNESS_LABEL_NATIVE.to_string(),
                HARNESS_LABEL_AGY.to_string(),
            ],
        ),
        CommandCatalogItem::new(
            CMD_SKILLS.to_string(),
            vec![
                CMD_MCP.to_string(),
                CMD_RULES.to_string(),
                CMD_MEMORY.to_string(),
                CMD_SKILL.to_string(),
                CMD_RELOAD.to_string(),
            ],
            format!("{CMD_SKILLS} | {CMD_MCP} | {CMD_SKILL} <load|unload> <id>"),
            CAT_PROGRESSIVE.to_string(),
            CAT_PROGRESSIVE.to_string(),
            vec![
                VENDOR_LABEL_AGENTSKILLS.to_string(),
                VENDOR_LABEL_CLAUDE.to_string(),
                VENDOR_LABEL_CODEX.to_string(),
                VENDOR_LABEL_ANTIGRAVITY.to_string(),
            ],
        ),
        CommandCatalogItem::new(
            CMD_SWARM.to_string(),
            vec![
                SWARM_SUB_ADD.to_string(),
                SWARM_SUB_POST.to_string(),
                SWARM_SUB_KILL.to_string(),
            ],
            format!("{CMD_SWARM} <status|title|add|post|kill|models>"),
            CAT_SWARM.to_string(),
            CAT_SWARM.to_string(),
            vec![HARNESS_LABEL_AGY.to_string()],
        ),
        CommandCatalogItem::new(
            CMD_CONNECT.to_string(),
            vec![
                CMD_HOST.to_string(),
                CMD_PEERS.to_string(),
                CMD_SYNC.to_string(),
                CMD_DISCONNECT.to_string(),
            ],
            format!("{CMD_CONNECT} <http://host:port> [token]"),
            CAT_INTEROP.to_string(),
            CAT_INTEROP.to_string(),
            vec![HARNESS_LABEL_NATIVE.to_string()],
        ),
        CommandCatalogItem::new(
            CMD_STATUS.to_string(),
            vec![
                CMD_CONTEXT.to_string(),
                CMD_COMPACT.to_string(),
                CMD_CLEAR.to_string(),
                CMD_HELP.to_string(),
            ],
            CMD_STATUS.to_string(),
            CAT_SESSION.to_string(),
            CAT_SESSION.to_string(),
            vec![
                HARNESS_LABEL_CLAUDE.to_string(),
                HARNESS_LABEL_CODEX.to_string(),
                HARNESS_LABEL_AGY.to_string(),
            ],
        ),
    ]
}
