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
    if let Some(escaped) = unescape_command_prefix(trimmed) {
        return Ok(AgentCommand::Prompt(escaped));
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
        CMD_PLAN => Ok(AgentCommand::Plan(opt_non_empty(rest))),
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
        CMD_CLEAR | CMD_RESET => Ok(AgentCommand::Clear),
        CMD_NEW => Ok(AgentCommand::NewSession),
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
        CMD_EXEC => {
            if rest.is_empty() {
                return Err(ERR_CMD_MISSING_ARG.to_string());
            }
            Ok(AgentCommand::ExecShell(rest.to_string()))
        }
        CMD_RUN => {
            if rest.is_empty() {
                return Ok(AgentCommand::RunWorkflow(None));
            }
            let mut r_tokens: SplitWhitespace<'_> = rest.split_whitespace();
            let first: &str = r_tokens.next().unwrap_or("");
            if first.eq_ignore_ascii_case(SUBCMD_WORKFLOW) {
                let tail: &str = rest.get(first.len()..).unwrap_or("").trim();
                return Ok(AgentCommand::RunWorkflow(opt_non_empty(tail)));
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
        CMD_RULES => Ok(AgentCommand::Rules),
        CMD_MEMORY => Ok(AgentCommand::Memory(opt_non_empty(rest))),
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
        CMD_THEME => Ok(AgentCommand::Theme(opt_non_empty(rest))),
        CMD_LANG | CMD_LANGUAGE => Ok(AgentCommand::Lang(opt_non_empty(rest))),
        CMD_WORKSPACE | CMD_CD => Ok(AgentCommand::Workspace(opt_non_empty(rest))),
        CMD_SNAPSHOT => Ok(AgentCommand::Snapshot(opt_non_empty(rest))),
        CMD_SNAPSHOTS => Ok(AgentCommand::Snapshots),
        CMD_ROLLBACK => Ok(AgentCommand::Rollback(opt_non_empty(rest))),
        CMD_SANDBOX => Ok(AgentCommand::Sandbox(opt_non_empty(rest))),
        CMD_CANCEL | CMD_STOP => Ok(AgentCommand::Cancel(opt_non_empty(rest))),
        CMD_RETRY => Ok(AgentCommand::Retry(opt_non_empty(rest))),
        CMD_EXPORT => Ok(AgentCommand::Export(opt_non_empty(rest))),
        CMD_PLUGINS => Ok(AgentCommand::Plugins(opt_non_empty(rest))),
        CMD_UPDATE => Ok(AgentCommand::Update(opt_non_empty(rest))),
        CMD_HELP => Ok(AgentCommand::Help),
        _ => Err(format_unknown_command_error(&head, &[])),
    }
}

/// Converts a string slice into `Some(String)` when non-empty, or `None` otherwise.
///
/// # Arguments
///
/// - `&str` - Trimmed argument slice.
///
/// # Returns
///
/// - `Option<String>` - Owned slice when non-empty.
#[must_use]
fn opt_non_empty(raw: &str) -> Option<String> {
    if raw.is_empty() {
        None
    } else {
        Some(raw.to_string())
    }
}

/// Unescapes leading literal-prompt escape sequences (`//...`, `\/...`, `\!...`) into a plain prompt string.
///
/// # Arguments
///
/// - `&str` - Trimmed input text.
///
/// # Returns
///
/// - `Option<String>` - Unescaped plain prompt text when escaped, or `None` for normal input.
#[must_use]
pub(crate) fn unescape_command_prefix(trimmed: &str) -> Option<String> {
    if let Some(rest) = trimmed.strip_prefix("//") {
        return Some(format!("/{rest}"));
    }
    if let Some(rest) = trimmed.strip_prefix("\\/") {
        return Some(format!("/{rest}"));
    }
    if let Some(rest) = trimmed.strip_prefix("\\!") {
        return Some(format!("!{rest}"));
    }
    None
}

/// Computes bounded Damerau-Levenshtein edit distance between two ASCII-lowercased command tokens.
///
/// # Arguments
///
/// - `&str` - First lowercase token.
/// - `&str` - Second lowercase token.
///
/// # Returns
///
/// - `usize` - Edit distance including adjacent transpositions.
#[must_use]
fn damerau_levenshtein(a: &str, b: &str) -> usize {
    let a_bytes: &[u8] = a.as_bytes();
    let b_bytes: &[u8] = b.as_bytes();
    let m: usize = a_bytes.len();
    let n: usize = b_bytes.len();
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let cols: usize = n + 1;
    let mut dp: Vec<usize> = vec![0usize; (m + 1) * cols];
    for i in 0..=m {
        dp[i * cols] = i;
    }
    for (j, cell) in dp.iter_mut().enumerate().take(n + 1) {
        *cell = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            let cost: usize = usize::from(a_bytes[i - 1] != b_bytes[j - 1]);
            let del: usize = dp[(i - 1) * cols + j] + 1;
            let ins: usize = dp[i * cols + (j - 1)] + 1;
            let sub: usize = dp[(i - 1) * cols + (j - 1)] + cost;
            let mut best: usize = del.min(ins).min(sub);
            if i > 1
                && j > 1
                && a_bytes[i - 1] == b_bytes[j - 2]
                && a_bytes[i - 2] == b_bytes[j - 1]
            {
                let trans: usize = dp[(i - 2) * cols + (j - 2)] + 1;
                best = best.min(trans);
            }
            dp[i * cols + j] = best;
        }
    }
    dp[m * cols + n]
}

/// Returns up to three closest known slash command suggestions for an unrecognized trigger.
///
/// # Arguments
///
/// - `&str` - Unknown slash command head (with or without leading `/`).
/// - `&[String]` - Optional additional runtime/plugin slash command triggers.
///
/// # Returns
///
/// - `Vec<String>` - Closest matching command triggers sorted by edit distance then length.
#[must_use]
pub(crate) fn suggest_similar_commands(unknown: &str, extra_triggers: &[String]) -> Vec<String> {
    let needle: String = unknown.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let needle_body: &str = needle.trim_start_matches('/');
    let max_dist: usize = MAX_CMD_SUGGESTION_DISTANCE.min(needle_body.len().max(1));
    let mut scored: Vec<(usize, usize, String)> = Vec::new();
    let mut candidates: Vec<&str> =
        Vec::with_capacity(ALL_KNOWN_SLASH_COMMANDS.len() + extra_triggers.len());
    candidates.extend_from_slice(ALL_KNOWN_SLASH_COMMANDS);
    for extra in extra_triggers.iter() {
        candidates.push(extra.as_str());
    }
    for cand in candidates {
        let cand_lc: String = cand.trim().to_ascii_lowercase();
        let cand_body: &str = cand_lc.trim_start_matches('/');
        if cand_body.is_empty() || cand_lc == needle {
            continue;
        }
        let dist: usize = damerau_levenshtein(needle_body, cand_body);
        let prefix_hit: bool = !needle_body.is_empty()
            && cand_body.starts_with(needle_body)
            && cand_body.len() <= needle_body.len() + 6;
        if (dist <= max_dist || prefix_hit)
            && !scored
                .iter()
                .any(|(_, _, existing): &(usize, usize, String)| existing == cand)
        {
            let rank_dist: usize = if prefix_hit { dist.min(1) } else { dist };
            scored.push((rank_dist, cand.len(), cand.to_string()));
        }
    }
    scored.sort_by(
        |lhs: &(usize, usize, String), rhs: &(usize, usize, String)| {
            lhs.0
                .cmp(&rhs.0)
                .then(lhs.1.cmp(&rhs.1))
                .then(lhs.2.cmp(&rhs.2))
        },
    );
    scored.truncate(3);
    scored
        .into_iter()
        .map(|(_, _, cmd): (usize, usize, String)| cmd)
        .collect()
}

/// Formats an actionable unknown-command error incorporating closest fuzzy suggestions when found.
///
/// # Arguments
///
/// - `&str` - Unrecognized slash command trigger.
/// - `&[String]` - Optional additional runtime/plugin slash command triggers.
///
/// # Returns
///
/// - `String` - Actionable error diagnostic containing suggested commands if any.
#[must_use]
pub(crate) fn format_unknown_command_error(unknown: &str, extra_triggers: &[String]) -> String {
    let suggestions: Vec<String> = suggest_similar_commands(unknown, extra_triggers);
    if suggestions.is_empty() {
        return ERR_CMD_UNKNOWN.to_string();
    }
    let formatted: String = suggestions
        .iter()
        .map(|s: &String| format!("`{s}`"))
        .collect::<Vec<String>>()
        .join(", ");
    format!(
        "unknown slash command `{unknown}`. Did you mean {formatted}? Run /help to view supported commands"
    )
}

/// Splits a single line of chained slash commands separated by `&&` or `;` outside quotes and escapes when the next segment starts with `/`.
///
/// Shell-forwarding commands (`/exec`, `/run`, `/git`, `/edit`, `/search`) and `!<cmd>` are returned intact so shell operators are never altered.
///
/// # Arguments
///
/// - `&str` - Trimmed single input line starting with `/`.
///
/// # Returns
///
/// - `Vec<String>` - Ordered unescaped command segments.
fn split_chained_slash_line(line: &str) -> Vec<String> {
    let head: String = line
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if RAW_SHELL_CHAIN_PREFIXES.contains(&head.as_str()) {
        return vec![line.to_string()];
    }
    let bytes: &[u8] = line.as_bytes();
    let len: usize = bytes.len();
    let mut out: Vec<String> = Vec::new();
    let mut current: String = String::new();
    let mut quote: Option<u8> = None;
    let mut i: usize = 0;
    while i < len {
        let ch: u8 = bytes[i];
        if quote.is_none() && ch == b'\\' && i + 1 < len {
            let next_ch: u8 = bytes[i + 1];
            if next_ch == b';' || next_ch == b'&' {
                current.push(next_ch as char);
                i += 2;
                continue;
            }
        }
        if let Some(q) = quote {
            if ch == b'\\' && i + 1 < len {
                if let Some(slice_str) = line.get(i..i + 2) {
                    current.push_str(slice_str);
                }
                i += 2;
                continue;
            }
            if ch == q {
                quote = None;
            }
            let ch_len: usize = line
                .get(i..)
                .and_then(|s: &str| s.chars().next())
                .map(|c: char| c.len_utf8())
                .unwrap_or(1);
            if let Some(slice_str) = line.get(i..i + ch_len) {
                current.push_str(slice_str);
            }
            i += ch_len;
            continue;
        }
        if ch == b'"' || ch == b'\'' {
            quote = Some(ch);
            current.push(ch as char);
            i += 1;
            continue;
        }
        let sep_len: usize = if ch == b';' {
            1
        } else if line
            .get(i..)
            .is_some_and(|s: &str| s.starts_with(CMD_CHAIN_AND))
        {
            CMD_CHAIN_AND.len()
        } else {
            0
        };
        if sep_len > 0 {
            let rest_after: &str = line.get(i + sep_len..).unwrap_or("").trim_start();
            let cur_trim: &str = current.trim();
            if !cur_trim.is_empty() && rest_after.starts_with('/') && !rest_after.starts_with("//")
            {
                let seg_head: String = cur_trim
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if !RAW_SHELL_CHAIN_PREFIXES.contains(&seg_head.as_str()) {
                    out.push(cur_trim.to_string());
                    current.clear();
                    i += sep_len;
                    while i < len && bytes[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    let tail_remaining: &str = line.get(i..).unwrap_or("");
                    let tail_head: String = tail_remaining
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if RAW_SHELL_CHAIN_PREFIXES.contains(&tail_head.as_str()) {
                        out.push(tail_remaining.trim().to_string());
                        return out;
                    }
                    continue;
                }
            }
        }
        let ch_len: usize = line
            .get(i..)
            .and_then(|s: &str| s.chars().next())
            .map(|c: char| c.len_utf8())
            .unwrap_or(1);
        if let Some(slice_str) = line.get(i..i + ch_len) {
            current.push_str(slice_str);
        }
        i += ch_len;
    }
    let tail: &str = current.trim();
    if !tail.is_empty() {
        out.push(tail.to_string());
    }
    out
}

/// Splits raw composer input into an ordered sequence of individual slash commands and/or plain prompts, supporting escaping, multi-line command batches, and `&&`/`;` chaining.
///
/// Escaped inputs (`//...`, `\/...`, `\!...`) remain a single literal prompt without splitting.
/// Plain multi-line prompts (including Markdown code fences) are never split.
///
/// # Arguments
///
/// - `&str` - Raw composer input string.
///
/// # Returns
///
/// - `Vec<String>` - Ordered entries to dispatch sequentially inside one session.
#[must_use]
pub(crate) fn split_command_batch(raw: &str) -> Vec<String> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if unescape_command_prefix(trimmed).is_some() {
        return vec![trimmed.to_string()];
    }
    let lines: Vec<&str> = trimmed.lines().collect();
    if lines.len() == 1 {
        if trimmed.starts_with('/') {
            return split_chained_slash_line(trimmed);
        }
        return vec![trimmed.to_string()];
    }
    let first_trim: &str = lines.first().copied().unwrap_or("").trim();
    let starts_with_cmd: bool = (first_trim.starts_with('/')
        && unescape_command_prefix(first_trim).is_none())
        || first_trim.starts_with('!');
    if !starts_with_cmd {
        return vec![trimmed.to_string()];
    }
    let first_head: String = first_trim
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if first_head == CMD_EDIT {
        return vec![trimmed.to_string()];
    }
    let mut entries: Vec<String> = Vec::new();
    let mut prompt_buf: Vec<&str> = Vec::new();
    let mut in_fence: bool = false;
    for raw_line in lines {
        let lt: &str = raw_line.trim();
        if lt.starts_with(CMD_FENCE_MARKER) {
            in_fence = !in_fence;
            prompt_buf.push(raw_line);
            continue;
        }
        if in_fence {
            prompt_buf.push(raw_line);
            continue;
        }
        if lt.is_empty() {
            if !prompt_buf.is_empty() {
                prompt_buf.push(raw_line);
            }
            continue;
        }
        let is_cmd_line: bool =
            (lt.starts_with('/') && unescape_command_prefix(lt).is_none()) || lt.starts_with('!');
        if is_cmd_line && prompt_buf.is_empty() {
            if lt.starts_with('/') {
                entries.extend(split_chained_slash_line(lt));
            } else {
                entries.push(lt.to_string());
            }
        } else {
            prompt_buf.push(raw_line);
        }
    }
    let trailing_prompt: String = prompt_buf.join("\n").trim().to_string();
    if !trailing_prompt.is_empty() {
        entries.push(trailing_prompt);
    }
    if entries.is_empty() {
        vec![trimmed.to_string()]
    } else {
        entries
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
                CMD_NEW.to_string(),
                CMD_CANCEL.to_string(),
                CMD_RETRY.to_string(),
                CMD_EXPORT.to_string(),
                CMD_HELP.to_string(),
            ],
            format!(
                "{CMD_STATUS} | {CMD_NEW} | {CMD_CLEAR} | {CMD_COMPACT} | {CMD_CANCEL} | {CMD_RETRY} | {CMD_EXPORT}"
            ),
            CAT_SESSION.to_string(),
            CAT_SESSION.to_string(),
            vec![
                HARNESS_LABEL_CLAUDE.to_string(),
                HARNESS_LABEL_CODEX.to_string(),
                HARNESS_LABEL_AGY.to_string(),
            ],
        ),
        CommandCatalogItem::new(
            CMD_SNAPSHOT.to_string(),
            vec![CMD_SNAPSHOTS.to_string(), CMD_ROLLBACK.to_string()],
            format!("{CMD_SNAPSHOT} [label|list|delete <id>] | {CMD_ROLLBACK} [id|latest|N]"),
            CAT_SESSION.to_string(),
            CAT_SESSION.to_string(),
            vec![HARNESS_LABEL_NATIVE.to_string()],
        ),
        CommandCatalogItem::new(
            CMD_SANDBOX.to_string(),
            vec![CMD_PLAN.to_string(), CMD_RUN.to_string()],
            format!(
                "{CMD_SANDBOX} [status|mode|audit|check] | {CMD_PLAN} [spec] | {CMD_RUN} [workflow|<cmd>]"
            ),
            CAT_EXECUTION.to_string(),
            CAT_EXECUTION.to_string(),
            vec![HARNESS_LABEL_NATIVE.to_string()],
        ),
        CommandCatalogItem::new(
            CMD_THEME.to_string(),
            vec![
                CMD_LANG.to_string(),
                CMD_WORKSPACE.to_string(),
                CMD_PLUGINS.to_string(),
                CMD_SETTINGS.to_string(),
                CMD_UPDATE.to_string(),
            ],
            format!(
                "{CMD_THEME} [light|dark|system] | {CMD_LANG} [tag] | {CMD_WORKSPACE} [path] | {CMD_PLUGINS} | {CMD_UPDATE} [check]"
            ),
            CAT_SESSION.to_string(),
            CAT_SESSION.to_string(),
            vec![HARNESS_LABEL_NATIVE.to_string()],
        ),
    ]
}
