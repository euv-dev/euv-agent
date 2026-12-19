use super::*;

/// Format helper methods for [`ExportFormat`].
impl ExportFormat {
    /// Returns the canonical file extension without a leading dot (`"md"` or `"json"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Output file extension string.
    #[must_use]
    pub fn file_extension(&self) -> &'static str {
        match self {
            Self::Markdown => EXPORT_EXT_MD,
            Self::Json => EXPORT_EXT_JSON,
        }
    }

    /// Returns the canonical lowercase format label (`"markdown"` or `"json"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Output format label string.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Markdown => EXPORT_LABEL_MD,
            Self::Json => EXPORT_LABEL_JSON,
        }
    }
}

/// Aggregation and human-readable formatting helpers for [`RedactionStats`].
impl RedactionStats {
    /// Returns the total number of sensitive items redacted across all categories.
    ///
    /// # Returns
    ///
    /// - `usize` - Total count of redacted items.
    #[must_use]
    pub fn total(&self) -> usize {
        self.get_known_secrets()
            + self.get_private_keys()
            + self.get_provider_tokens()
            + self.get_jwt_tokens()
            + self.get_auth_secrets()
            + self.get_url_credentials()
            + self.get_home_paths()
            + self.get_emails()
            + self.get_phone_numbers()
            + self.get_ip_addresses()
            + self.get_personal_ids()
    }

    /// Returns `true` when zero sensitive items were redacted across all categories.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when [`Self::total`] equals zero.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }

    /// Adds all category counts from `other` into `self`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Secondary redaction statistics to merge.
    pub fn merge(&mut self, other: &Self) {
        let next_known: usize = self.get_known_secrets() + other.get_known_secrets();
        let next_keys: usize = self.get_private_keys() + other.get_private_keys();
        let next_tokens: usize = self.get_provider_tokens() + other.get_provider_tokens();
        let next_jwt: usize = self.get_jwt_tokens() + other.get_jwt_tokens();
        let next_auth: usize = self.get_auth_secrets() + other.get_auth_secrets();
        let next_url: usize = self.get_url_credentials() + other.get_url_credentials();
        let next_home: usize = self.get_home_paths() + other.get_home_paths();
        let next_emails: usize = self.get_emails() + other.get_emails();
        let next_phones: usize = self.get_phone_numbers() + other.get_phone_numbers();
        let next_ips: usize = self.get_ip_addresses() + other.get_ip_addresses();
        let next_ids: usize = self.get_personal_ids() + other.get_personal_ids();
        let _: &mut Self = self
            .set_known_secrets(next_known)
            .set_private_keys(next_keys)
            .set_provider_tokens(next_tokens)
            .set_jwt_tokens(next_jwt)
            .set_auth_secrets(next_auth)
            .set_url_credentials(next_url)
            .set_home_paths(next_home)
            .set_emails(next_emails)
            .set_phone_numbers(next_phones)
            .set_ip_addresses(next_ips)
            .set_personal_ids(next_ids);
    }

    /// Formats a concise human-readable redaction summary listing every non-zero category.
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable summary suitable for Markdown headers and UI notifications.
    #[must_use]
    pub fn summary_text(&self) -> String {
        let total: usize = self.total();
        if total == 0 {
            return REDACTION_NONE_SUMMARY.to_string();
        }
        let counts: [usize; 11] = [
            self.get_known_secrets(),
            self.get_private_keys(),
            self.get_provider_tokens(),
            self.get_jwt_tokens(),
            self.get_auth_secrets(),
            self.get_url_credentials(),
            self.get_home_paths(),
            self.get_emails(),
            self.get_phone_numbers(),
            self.get_ip_addresses(),
            self.get_personal_ids(),
        ];
        let mut parts: Vec<String> = Vec::new();
        for (idx, count) in counts.iter().enumerate() {
            if *count > 0
                && let Some(label) = STAT_LABELS.get(idx)
            {
                parts.push(format!("{label}={count}"));
            }
        }
        format!("{total} item(s) redacted ({})", parts.join(", "))
    }
}

/// Read-only accessors enforcing the non-bypassable [`SanitizedExportPayload`] guarantee.
impl SanitizedExportPayload {
    /// Returns the verified, privacy-redacted serialized transcript text.
    ///
    /// # Returns
    ///
    /// - `&str` - Final sanitized Markdown or JSON transcript string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        let Self { content, .. } = self;
        content.as_str()
    }

    /// Returns the exact cumulative [`RedactionStats`] recorded while producing this payload.
    ///
    /// # Returns
    ///
    /// - `&RedactionStats` - Per-category redaction count breakdown.
    #[must_use]
    pub fn stats(&self) -> &RedactionStats {
        let Self { stats, .. } = self;
        stats
    }

    /// Returns the [`ExportFormat`] of this sanitized payload.
    ///
    /// # Returns
    ///
    /// - `ExportFormat` - Markdown or JSON output format.
    #[must_use]
    pub fn format(&self) -> ExportFormat {
        let Self { format, .. } = self;
        *format
    }
}

/// Optional field accessors for [`ExportMessageRecord`].
impl ExportMessageRecord {
    /// Returns the optional token usage telemetry attached to this message.
    ///
    /// # Returns
    ///
    /// - `Option<&ExportTokenUsage>` - Borrowed token usage summary when present.
    #[must_use]
    pub fn token_usage(&self) -> Option<&ExportTokenUsage> {
        let Self { token_usage, .. } = self;
        token_usage.as_ref()
    }
}

/// Optional field accessors for [`ConversationExportInput`].
impl ConversationExportInput {
    /// Returns the optional [`TaskCharter`] included in this export input.
    ///
    /// # Returns
    ///
    /// - `Option<&TaskCharter>` - Borrowed Mission Charter when present.
    #[must_use]
    pub fn task_charter(&self) -> Option<&TaskCharter> {
        let Self { task_charter, .. } = self;
        task_charter.as_ref()
    }

    /// Returns the optional [`CoordinationMetrics`] included in this export input.
    ///
    /// # Returns
    ///
    /// - `Option<&CoordinationMetrics>` - Borrowed coordination metrics when present.
    #[must_use]
    pub fn coordination_metrics(&self) -> Option<&CoordinationMetrics> {
        let Self {
            coordination_metrics,
            ..
        } = self;
        coordination_metrics.as_ref()
    }
}

/// Pure-Rust deterministic redaction and post-condition verification methods for [`PrivacyRedactor`].
impl PrivacyRedactor {
    /// Builds a [`PrivacyRedactor`] from raw runtime secret values, filtering out short entries (`len < 6`), deduplicating, and sorting longest-first.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Raw known runtime secrets collected from vaults, model configs, voice configs, pairing profiles, and A2A peers.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized deterministic redactor ready for two-pass scrubbing.
    #[must_use]
    pub fn from_known_secrets(secrets: &[String]) -> Self {
        let mut seen: HashSet<String> = HashSet::new();
        let mut normalized: Vec<String> = Vec::new();
        for raw in secrets.iter() {
            let trimmed: &str = raw.trim();
            if trimmed.len() < MIN_KNOWN_SECRET_LEN {
                continue;
            }
            if trimmed.starts_with(VAULT_SECRET_REF_PREFIX)
                || trimmed.starts_with(VAULT_ENV_REF_PREFIX)
                || trimmed.starts_with(REDACTED_MARKER_PREFIX)
            {
                continue;
            }
            if seen.insert(trimmed.to_string()) {
                normalized.push(trimmed.to_string());
            }
        }
        normalized.sort_by(|left: &String, right: &String| {
            right.len().cmp(&left.len()).then_with(|| left.cmp(right))
        });
        Self {
            known_secrets: normalized,
        }
    }

    /// Returns the normalized, longest-first list of known runtime secrets enforced by this redactor.
    ///
    /// # Returns
    ///
    /// - `&[String]` - Active known secret values (`len >= 6`).
    #[must_use]
    pub fn known_secrets(&self) -> &[String] {
        let Self { known_secrets } = self;
        known_secrets.as_slice()
    }

    /// Applies all privacy and secret redaction passes to `input`, updating `stats` with exact per-category counts.
    ///
    /// # Arguments
    ///
    /// - `&str` - Arbitrary input text to scrub.
    /// - `&mut RedactionStats` - Mutable category counters incremented for every redaction applied.
    ///
    /// # Returns
    ///
    /// - `String` - Privacy-redacted output text.
    #[must_use]
    pub fn redact_text(&self, input: &str, stats: &mut RedactionStats) -> String {
        if input.is_empty() {
            return String::new();
        }
        let step1: String = redact_known_secrets(input, self.known_secrets(), stats);
        let step2: String = redact_pem_private_keys(&step1, stats);
        let step3: String = redact_provider_tokens(&step2, stats);
        let step4: String = redact_jwt_tokens(&step3, stats);
        let step5: String = redact_url_credentials(&step4, stats);
        let step6: String = redact_auth_and_kv_secrets(&step5, stats);
        let step7: String = redact_home_paths(&step6, stats);
        let step8: String = redact_emails(&step7, stats);
        let step9: String = redact_personal_ids(&step8, stats);
        let step10: String = redact_phone_numbers(&step9, stats);
        redact_ipv4_addresses(&step10, stats)
    }

    /// Verifies that zero configured known runtime secrets (`len >= 6`, raw or JSON-escaped) and zero PEM private key headers remain anywhere in `output`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Final serialized Markdown or JSON transcript string to verify.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when post-conditions hold, or `Err(String)` if any secret or PEM private key header leaked.
    pub fn verify_no_known_secrets_remain(&self, output: &str) -> Result<(), String> {
        for secret in self.known_secrets().iter() {
            if secret.len() < MIN_KNOWN_SECRET_LEN {
                continue;
            }
            if output.contains(secret.as_str()) {
                return Err(format!(
                    "privacy post-condition failed: configured runtime secret (len {}) remained in output",
                    secret.len()
                ));
            }
            if let Ok(escaped_quoted) = to_string(secret)
                && escaped_quoted.len() >= 2
            {
                let escaped_inner: &str = &escaped_quoted[1..escaped_quoted.len() - 1];
                if escaped_inner != secret.as_str()
                    && escaped_inner.len() >= MIN_KNOWN_SECRET_LEN
                    && output.contains(escaped_inner)
                {
                    return Err(format!(
                        "privacy post-condition failed: escaped runtime secret (len {}) remained in output",
                        secret.len()
                    ));
                }
            }
        }
        if contains_pem_private_key_header(output) {
            return Err(ERR_POSTCONDITION_PEM_REMAINED.to_string());
        }
        Ok(())
    }

    /// Exports all facts and episodes from `index` in `format`, scrubbing every field and serialized output with two-pass redaction and strict post-condition verification.
    ///
    /// # Arguments
    ///
    /// - `&EngramMemoryIndex` - Source associative memory index to export.
    /// - `EngramExchangeFormat` - Target line-oriented wire format (`Jsonl` or `Tsv`).
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Verified redacted JSONL or TSV knowledge pack free of configured secrets and private key headers.
    pub fn export_redacted_engram_pack(
        &self,
        index: &EngramMemoryIndex,
        format: EngramExchangeFormat,
    ) -> Result<String, String> {
        let records: Vec<EngramExportRecord> = index.export_records();
        let mut stats: RedactionStats = RedactionStats::default();
        let redacted_records: Vec<EngramExportRecord> = records
            .iter()
            .map(|record: &EngramExportRecord| {
                let subject: String = self.redact_text(record.get_subject(), &mut stats);
                let relation: String = self.redact_text(record.get_relation(), &mut stats);
                let object: String = self.redact_text(record.get_object(), &mut stats);
                let text: String = self.redact_text(record.get_text(), &mut stats);
                let tag: String = self.redact_text(record.get_tag(), &mut stats);
                EngramExportRecord::new(subject, relation, object, text, tag)
            })
            .collect();
        let serialized: String =
            EngramMemoryIndex::serialize_export_records(&redacted_records, format)
                .ok_or_else(|| ERR_ENGRAM_PACK_SERIALIZE.to_string())?;
        let mut pass2_stats: RedactionStats = RedactionStats::default();
        let final_output: String = self.redact_text(&serialized, &mut pass2_stats);
        self.verify_no_known_secrets_remain(&final_output)?;
        Ok(final_output)
    }

    /// Imports a JSONL or TSV Engram knowledge pack string into a fresh [`EngramMemoryIndex`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw UTF-8 JSONL or TSV Engram exchange payload.
    /// - `EngramExchangeFormat` - Wire format of `raw` (`Jsonl` or `Tsv`).
    ///
    /// # Returns
    ///
    /// - `EngramMemoryIndex` - Populated memory index containing all valid imported records.
    #[must_use]
    pub fn import_engram_pack(raw: &str, format: EngramExchangeFormat) -> EngramMemoryIndex {
        let mut index: EngramMemoryIndex = EngramMemoryIndex::new();
        let _: usize = index.import_exchange_str(raw, format);
        index
    }
}

/// Static associated API wrappers on `SanitizedExportPayload`.
impl SanitizedExportPayload {
    /// Exports a complete conversation transcript in Markdown or JSON format with a code-level two-pass privacy redaction guarantee and post-condition verification.
    ///
    /// # Arguments
    ///
    /// - `&ConversationExportInput` - Complete unfiltered conversation messages, timelines, tool calls, dynamic blocks, charter, metrics, and known runtime secrets.
    /// - `ExportFormat` - Target serialized output format (`Markdown` or `Json`).
    ///
    /// # Returns
    ///
    /// - `Result<SanitizedExportPayload, String>` - Verified non-bypassable [`SanitizedExportPayload`] or diagnostic error if serialization or post-condition verification failed.
    pub fn export_transcript(
        input: &ConversationExportInput,
        format: ExportFormat,
    ) -> Result<SanitizedExportPayload, String> {
        export_sanitized_transcript(input, format)
    }

    /// Atomically writes a verified [`SanitizedExportPayload`] into `dir`, creating `dir` when needed.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination directory path (for example `<workspace>/exports`).
    /// - `&str` - Base filename stem without extension.
    /// - `&SanitizedExportPayload` - Non-bypassable verified transcript payload.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Final written file path on success or filesystem error message.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn write_to_dir(
        dir: &Path,
        filename_stem: &str,
        payload: &SanitizedExportPayload,
    ) -> Result<PathBuf, String> {
        write_sanitized_export_to_dir(dir, filename_stem, payload)
    }

    /// Computes the virtual export path on WebAssembly targets without touching a host filesystem.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination directory label.
    /// - `&str` - Base filename stem without extension.
    /// - `&SanitizedExportPayload` - Non-bypassable verified transcript payload.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Virtual destination path matching native naming.
    #[cfg(target_arch = "wasm32")]
    pub fn write_to_dir(
        dir: &Path,
        filename_stem: &str,
        payload: &SanitizedExportPayload,
    ) -> Result<PathBuf, String> {
        write_sanitized_export_to_dir(dir, filename_stem, payload)
    }
}
