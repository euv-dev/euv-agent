use super::*;

/// Input parsing helpers for [`ApprovalPromptChoice`].
impl ApprovalPromptChoice {
    /// Parses a trimmed case-insensitive user choice token into an [`ApprovalPromptChoice`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw input token entered at the approval prompt.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matched approval choice when recognized.
    #[must_use]
    pub fn parse_input(raw: &str) -> Option<Self> {
        parse_approval_choice(raw)
    }
}

/// Pure `std::io` line reader, approval prompt loop, and slash-command completion helpers on [`InteractiveTerminal`].
impl InteractiveTerminal {
    /// Reads a single line from `reader`, returning `Ok(None)` cleanly on EOF.
    ///
    /// # Arguments
    ///
    /// - `&mut R` - Buffered input stream.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Line without trailing newline, `Ok(None)` at EOF, or I/O error.
    pub fn read_line<R>(reader: &mut R) -> Result<Option<String>, String>
    where
        R: BufRead,
    {
        let mut line: String = String::new();
        let bytes: usize = reader
            .read_line(&mut line)
            .map_err(|err: io::Error| format!("{ERR_READ_STDIN_FAILED}: {err}"))?;
        if bytes == 0 {
            return Ok(None);
        }
        let cleaned: String = line.trim_end_matches(['\r', '\n']).to_string();
        Ok(Some(cleaned))
    }

    /// Reads the entire contents of `reader` into a UTF-8 `String` for piped stdin prompts.
    ///
    /// # Arguments
    ///
    /// - `&mut R` - Buffered input stream.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Complete buffered text or I/O error diagnostic.
    pub fn read_all_stdin<R>(reader: &mut R) -> Result<String, String>
    where
        R: BufRead,
    {
        let mut buf: String = String::new();
        let _: usize = reader
            .read_to_string(&mut buf)
            .map_err(|err: io::Error| format!("{ERR_READ_STDIN_FAILED}: {err}"))?;
        Ok(buf)
    }

    /// Prompts the user interactively for a decision on `approval`, supporting `[i]nspect` JSON inspection loops and fail-closed `Deny` on EOF.
    ///
    /// # Arguments
    ///
    /// - `&mut R` - Buffered input stream supplying user choices.
    /// - `&mut W` - Output stream displaying the prompt and optional inspected JSON.
    /// - `&LlmPendingApproval` - Pending permission approval descriptor.
    /// - `bool` - When `true`, renders ANSI color highlights.
    ///
    /// # Returns
    ///
    /// - `Result<ApprovalPromptChoice, String>` - Terminal approval decision (`Approve`, `ApproveBypassSandbox`, `Deny`, or `YoloThread`) or I/O error.
    pub fn prompt_approval<R, W>(
        reader: &mut R,
        writer: &mut W,
        approval: &LlmPendingApproval,
        color_enabled: bool,
    ) -> Result<ApprovalPromptChoice, String>
    where
        R: BufRead,
        W: Write,
    {
        write_approval_banner(writer, approval, color_enabled)?;
        loop {
            write!(writer, "{APPROVAL_PROMPT_LABEL}")
                .map_err(|err: io::Error| format!("{ERR_WRITE_PROMPT_FAILED}: {err}"))?;
            writer
                .flush()
                .map_err(|err: io::Error| format!("{ERR_WRITE_PROMPT_FAILED}: {err}"))?;
            let Some(raw_line) = Self::read_line(reader)? else {
                return Ok(ApprovalPromptChoice::Deny);
            };
            match ApprovalPromptChoice::parse_input(&raw_line) {
                Some(ApprovalPromptChoice::InspectJson) => {
                    let pretty: String = to_string_pretty(approval)
                        .map_err(|err: Error| format!("{ERR_SERIALIZE_APPROVAL_FAILED}: {err}"))?;
                    writeln!(writer, "{pretty}")
                        .map_err(|err: io::Error| format!("{ERR_WRITE_PROMPT_FAILED}: {err}"))?;
                }
                Some(decision) => return Ok(decision),
                None => {
                    writeln!(writer, "{APPROVAL_INVALID_HINT}")
                        .map_err(|err: io::Error| format!("{ERR_WRITE_PROMPT_FAILED}: {err}"))?;
                }
            }
        }
    }

    /// Returns all slash commands in `catalog` whose trigger or aliases start with the normalized `prefix`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Partial slash command prefix (for example `"/mo"` or `"/mo ?"`).
    /// - `&[CommandCatalogItem]` - Canonical slash command catalog from [`SlashCommandRouter::catalog`].
    ///
    /// # Returns
    ///
    /// - `Vec<CommandCatalogItem>` - Ordered matching catalog entries.
    #[must_use]
    pub fn complete_slash_command(
        prefix: &str,
        catalog: &[CommandCatalogItem],
    ) -> Vec<CommandCatalogItem> {
        let needle: String = normalize_slash_prefix(prefix);
        catalog
            .iter()
            .filter(|item: &&CommandCatalogItem| {
                if needle.is_empty() || needle == "/" {
                    return true;
                }
                let trig_match: bool = item
                    .get_trigger()
                    .to_ascii_lowercase()
                    .starts_with(needle.as_str());
                let alias_match: bool = item
                    .get_aliases()
                    .iter()
                    .any(|al: &String| al.to_ascii_lowercase().starts_with(needle.as_str()));
                trig_match || alias_match
            })
            .cloned()
            .collect()
    }

    /// Formats matching slash command completions for `prefix` into readable multi-line terminal output.
    ///
    /// # Arguments
    ///
    /// - `&str` - Partial slash command prefix.
    /// - `&[CommandCatalogItem]` - Canonical slash command catalog.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted completion listing or empty-match notice.
    #[must_use]
    pub fn format_slash_completions(prefix: &str, catalog: &[CommandCatalogItem]) -> String {
        let matches: Vec<CommandCatalogItem> = Self::complete_slash_command(prefix, catalog);
        if matches.is_empty() {
            return SLASH_COMPLETION_NONE.to_string();
        }
        let mut lines: Vec<String> = Vec::with_capacity(matches.len().saturating_add(1));
        lines.push(SLASH_COMPLETION_HEADER.to_string());
        for item in matches.iter() {
            if item.get_aliases().is_empty() {
                lines.push(format!("  {} — {}", item.get_usage(), item.get_summary()));
            } else {
                lines.push(format!(
                    "  {} [{}] — {}",
                    item.get_usage(),
                    item.get_aliases().join(", "),
                    item.get_summary()
                ));
            }
        }
        lines.join("\n")
    }
}
