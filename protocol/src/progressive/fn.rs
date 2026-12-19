use super::*;

/// Estimates the token count of UTF-8 text deterministically using a four-character heuristic.
///
/// # Arguments
///
/// - `&str` - Text content to measure.
///
/// # Returns
///
/// - `usize` - Estimated non-negative token count.
#[must_use]
pub(crate) fn estimate_tokens(text: &str) -> usize {
    let char_count: usize = text.chars().count();
    if char_count == 0 {
        return 0;
    }
    char_count.div_ceil(CHARS_PER_ESTIMATED_TOKEN)
}

/// Resolves a mainstream agent vendor identifier string into its typed `AgentRuleVendor` variant.
///
/// # Arguments
///
/// - `&str` - Lowercase vendor identifier tag.
///
/// # Returns
///
/// - `AgentRuleVendor` - Matched vendor variant defaulting to `AgentRuleVendor::AgentSkills`.
#[must_use]
pub(crate) fn vendor_from_tag(tag: &str) -> AgentRuleVendor {
    match tag {
        VENDOR_TAG_CLAUDE => AgentRuleVendor::ClaudeCode,
        VENDOR_TAG_CODEX => AgentRuleVendor::Codex,
        VENDOR_TAG_ANTIGRAVITY => AgentRuleVendor::Antigravity,
        VENDOR_TAG_GEMINI => AgentRuleVendor::GeminiCli,
        VENDOR_TAG_CURSOR => AgentRuleVendor::Cursor,
        VENDOR_TAG_WINDSURF => AgentRuleVendor::Windsurf,
        VENDOR_TAG_COPILOT => AgentRuleVendor::Copilot,
        VENDOR_TAG_CLINE => AgentRuleVendor::Cline,
        VENDOR_TAG_OPENCODE => AgentRuleVendor::OpenCode,
        _ => AgentRuleVendor::AgentSkills,
    }
}

/// Parses optional YAML frontmatter from a Markdown skill or rule document.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 document text.
///
/// # Returns
///
/// - `ParsedFrontmatter` - Extracted metadata fields, globs, activation policy, and stripped body.
#[must_use]
pub(crate) fn parse_frontmatter(raw: &str) -> ParsedFrontmatter {
    let normalized: String = raw.replace("\r\n", "\n");
    let mut lines: Vec<&str> = normalized.lines().collect();
    if lines.first().map(|line: &&str| line.trim()) != Some(FRONTMATTER_DELIMITER) {
        return ParsedFrontmatter::new(
            String::new(),
            String::new(),
            Vec::new(),
            RuleActivationKind::ModelDecision,
            BTreeMap::new(),
            normalized,
        );
    }
    let closing_idx: Option<usize> = lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, line): &(usize, &&str)| line.trim() == FRONTMATTER_DELIMITER)
        .map(|(idx, _): (usize, &&str)| idx);
    let Some(end_idx) = closing_idx else {
        return ParsedFrontmatter::new(
            String::new(),
            String::new(),
            Vec::new(),
            RuleActivationKind::ModelDecision,
            BTreeMap::new(),
            normalized,
        );
    };
    let header_lines: Vec<&str> = lines.drain(1..end_idx).collect();
    let header_yaml: String = header_lines.join("\n");
    let body_lines: Vec<&str> = lines.into_iter().skip(2).collect();
    let body_text: String = body_lines.join("\n").trim_start_matches('\n').to_string();
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let mut globs: Vec<String> = Vec::new();
    let mut name: String = String::new();
    let mut description: String = String::new();
    let mut always_apply: bool = false;
    let mut trigger_val: String = String::new();
    if let Ok(yaml_val) = serde_yaml::from_str::<Value>(&header_yaml)
        && let Some(mapping) = yaml_val.as_mapping()
    {
        for (k_val, v_val) in mapping.iter() {
            let Some(key_str) = k_val.as_str() else {
                continue;
            };
            if key_str == FRONTMATTER_KEY_GLOBS {
                if let Some(seq) = v_val.as_sequence() {
                    for entry in seq.iter() {
                        if let Some(glob_str) = entry.as_str() {
                            let trimmed: &str = glob_str.trim();
                            if !trimmed.is_empty() {
                                globs.push(trimmed.to_string());
                            }
                        }
                    }
                } else if let Some(single_glob) = v_val.as_str() {
                    for part in single_glob.split(',') {
                        let trimmed: &str = part.trim();
                        if !trimmed.is_empty() {
                            globs.push(trimmed.to_string());
                        }
                    }
                }
            } else if key_str == FRONTMATTER_KEY_ALWAYS_APPLY {
                if let Some(flag) = v_val.as_bool() {
                    always_apply = flag;
                } else if let Some(text) = v_val.as_str() {
                    always_apply = text.trim().eq_ignore_ascii_case(YAML_BOOL_TRUE);
                }
            } else if let Some(text) = v_val.as_str() {
                let clean: String = text.trim().to_string();
                if key_str == FRONTMATTER_KEY_NAME {
                    name = clean.clone();
                } else if key_str == FRONTMATTER_KEY_DESCRIPTION {
                    description = clean.clone();
                } else if key_str == FRONTMATTER_KEY_TRIGGER {
                    trigger_val = clean.clone();
                }
                let _: Option<String> = fields.insert(key_str.to_string(), clean);
            } else if let Some(flag) = v_val.as_bool() {
                let _: Option<String> = fields.insert(key_str.to_string(), flag.to_string());
            }
        }
    }
    let activation: RuleActivationKind =
        if always_apply || trigger_val.eq_ignore_ascii_case(TRIGGER_ALWAYS_ON) {
            RuleActivationKind::AlwaysOn
        } else if !globs.is_empty() || trigger_val.eq_ignore_ascii_case(TRIGGER_GLOB) {
            RuleActivationKind::GlobMatched
        } else if trigger_val.eq_ignore_ascii_case(TRIGGER_MANUAL) {
            RuleActivationKind::ManualOnly
        } else {
            RuleActivationKind::ModelDecision
        };
    ParsedFrontmatter::new(name, description, globs, activation, fields, body_text)
}

/// Validates that a Tier 2 relative resource path stays strictly inside the owning skill root.
///
/// # Arguments
///
/// - `&str` - Candidate relative resource path.
///
/// # Returns
///
/// - `bool` - `true` when the path is non-empty, relative, and contains no parent-directory traversal.
#[must_use]
pub(crate) fn is_safe_resource_rel_path(rel_path: &str) -> bool {
    let trimmed: &str = rel_path.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.starts_with('\\') {
        return false;
    }
    if trimmed.contains(':') {
        return false;
    }
    for segment in trimmed.split(['/', '\\']) {
        if segment == ".." || segment.is_empty() {
            return false;
        }
    }
    true
}

/// Evaluates whether a relative file path matches a mainstream rule glob expression (`*`, `**`, `?`).
///
/// # Arguments
///
/// - `&str` - Glob pattern string (for example `**/*.rs` or `src/*.ts`).
/// - `&str` - Normalized relative file path using `/` separators.
///
/// # Returns
///
/// - `bool` - `true` when `rel_path` matches `pattern`.
#[must_use]
pub(crate) fn matches_glob_pattern(pattern: &str, rel_path: &str) -> bool {
    let pat_clean: String = pattern.trim().replace('\\', "/");
    let path_clean: String = rel_path.trim().replace('\\', "/");
    let pat_chars: Vec<char> = pat_clean.chars().collect();
    let path_chars: Vec<char> = path_clean.chars().collect();
    glob_match_slice(&pat_chars, &path_chars)
}

/// Recursive wildcard matcher supporting `**`, `*`, and `?` over Unicode scalar slices.
///
/// # Arguments
///
/// - `&[char]` - Remaining pattern characters.
/// - `&[char]` - Remaining path characters.
///
/// # Returns
///
/// - `bool` - `true` when the remaining path matches the remaining pattern.
fn glob_match_slice(pat: &[char], text: &[char]) -> bool {
    if pat.is_empty() {
        return text.is_empty();
    }
    if pat.len() >= 2 && pat[0] == '*' && pat[1] == '*' {
        let mut next_pat: &[char] = &pat[2..];
        if next_pat.first() == Some(&'/') {
            next_pat = &next_pat[1..];
        }
        if glob_match_slice(next_pat, text) {
            return true;
        }
        for split in 1..=text.len() {
            if glob_match_slice(next_pat, &text[split..]) {
                return true;
            }
        }
        return false;
    }
    if pat[0] == '*' {
        if glob_match_slice(&pat[1..], text) {
            return true;
        }
        for split in 1..=text.len() {
            if text[split - 1] == '/' {
                break;
            }
            if glob_match_slice(&pat[1..], &text[split..]) {
                return true;
            }
        }
        return false;
    }
    if text.is_empty() {
        return false;
    }
    if pat[0] == '?' || pat[0] == text[0] {
        return glob_match_slice(&pat[1..], &text[1..]);
    }
    false
}

/// Extracts the first MCP server mapping from a YAML configuration document as a JSON object string.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 YAML configuration text.
///
/// # Returns
///
/// - `Option<String>` - Serialized JSON object mapping server names to raw config objects when present.
#[must_use]
pub(crate) fn extract_yaml_mcp_json(raw_yaml: &str) -> Option<String> {
    let parsed: Value = serde_yaml::from_str::<Value>(raw_yaml).ok()?;
    if let Some(mapping) = parsed.as_mapping() {
        for key_name in YAML_MCP_ROOT_KEYS.iter() {
            let lookup: Value = Value::String((*key_name).to_string());
            if let Some(sub) = mapping.get(&lookup)
                && sub.is_mapping()
            {
                return to_string(sub).ok();
            }
        }
    }
    None
}
