use super::*;

impl ConversationRole {
    /// Returns the canonical lowercase wire string for this conversation role.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"user"`, `"assistant"`, or `"system"`.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => CONVERSATION_ROLE_USER,
            Self::Assistant => CONVERSATION_ROLE_ASSISTANT,
            Self::System => CONVERSATION_ROLE_SYSTEM,
        }
    }

    /// Parses a conversation role from its wire string with safe fallback to [`Self::Assistant`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Wire role label.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed participant role.
    #[must_use]
    pub fn parse_wire(raw: &str) -> Self {
        match raw.trim() {
            CONVERSATION_ROLE_USER => Self::User,
            CONVERSATION_ROLE_SYSTEM => Self::System,
            _ => Self::Assistant,
        }
    }
}

impl ConversationToolStatus {
    /// Returns the canonical lowercase wire string for this tool status.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"pending"`, `"running"`, `"succeeded"`, or `"failed"`.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => CONVERSATION_TOOL_STATUS_PENDING,
            Self::Running => CONVERSATION_TOOL_STATUS_RUNNING,
            Self::Succeeded => CONVERSATION_TOOL_STATUS_SUCCEEDED,
            Self::Failed => CONVERSATION_TOOL_STATUS_FAILED,
        }
    }

    /// Parses a tool status from its wire string with safe fallback to [`Self::Pending`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Wire tool status label.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed tool status.
    #[must_use]
    pub fn parse_wire(raw: &str) -> Self {
        match raw.trim() {
            CONVERSATION_TOOL_STATUS_RUNNING => Self::Running,
            CONVERSATION_TOOL_STATUS_SUCCEEDED => Self::Succeeded,
            CONVERSATION_TOOL_STATUS_FAILED => Self::Failed,
            _ => Self::Pending,
        }
    }
}

impl ConversationMessage {
    /// Returns `true` when this message originated from a delegated sub-agent or Swarm worker report.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for assistant sub-agent report messages.
    #[must_use]
    pub fn is_subagent_dispatched(&self) -> bool {
        if self.get_role() != ConversationRole::Assistant {
            return false;
        }
        let author: &str = self.get_author().trim();
        if author.starts_with('@') && author.len() > 1 {
            return true;
        }
        self.get_content()
            .trim_start()
            .starts_with(CONVERSATION_SUBAGENT_REPORT_PREFIX)
    }
}

impl ConversationThread {
    /// Truncates a UTF-8 call payload string to `max_bytes` on a valid character boundary.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw argument or output payload.
    /// - `usize` - Maximum UTF-8 byte budget before appending `"..."`.
    ///
    /// # Returns
    ///
    /// - `String` - Bounded UTF-8 text.
    #[must_use]
    pub fn truncate_persisted_call_text(raw: &str, max_bytes: usize) -> String {
        if raw.len() <= max_bytes {
            return raw.to_string();
        }
        let mut end: usize = max_bytes.min(raw.len());
        while end > 0 && !raw.is_char_boundary(end) {
            end -= 1;
        }
        let mut out: String = String::with_capacity(end + CONVERSATION_ELLIPSIS.len());
        out.push_str(&raw[..end]);
        out.push_str(CONVERSATION_ELLIPSIS);
        out
    }

    /// Returns a persistence-safe clone with oversized tool-call payloads bounded to [`CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES`].
    ///
    /// # Returns
    ///
    /// - `Self` - Bounded thread copy suitable for atomic JSON storage.
    #[must_use]
    pub fn sanitized_for_persistence(&self) -> Self {
        let mut copy: Self = self.clone();
        for rec in copy.get_mut_call_records().iter_mut() {
            if rec.get_arguments_json().len() > CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES {
                let next_in: String = Self::truncate_persisted_call_text(
                    rec.get_arguments_json(),
                    CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES,
                );
                let _: &mut AgentCallRecord = rec.set_arguments_json(next_in);
            }
            if rec.get_output_text().len() > CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES {
                let next_out: String = Self::truncate_persisted_call_text(
                    rec.get_output_text(),
                    CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES,
                );
                let _: &mut AgentCallRecord = rec.set_output_text(next_out);
            }
        }
        copy
    }

    /// Normalizes a restored thread loaded from disk so stale `Running` / `AwaitingApproval` statuses recover cleanly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Fallback timestamp applied when `created_at` or `updated_at` is empty.
    pub fn normalize_restored(&mut self, fallback_timestamp: &str) {
        if self.get_title().trim().is_empty() {
            let _: &mut Self = self.set_title(CONVERSATION_DEFAULT_THREAD_TITLE.to_string());
        }
        let fallback_ts: String = if self.get_updated_at().trim().is_empty() {
            fallback_timestamp.to_string()
        } else {
            self.get_updated_at().clone()
        };
        if self.get_updated_at().trim().is_empty() {
            let _: &mut Self = self.set_updated_at(fallback_ts.clone());
        }
        if self.get_created_at().trim().is_empty() {
            let _: &mut Self = self.set_created_at(fallback_ts);
        }
        let self_id: String = self.get_id().clone();
        let clean_parent: Option<String> = self
            .try_get_parent_thread_id()
            .as_deref()
            .map(str::trim)
            .filter(|p: &&str| !p.is_empty() && *p != self_id.as_str())
            .map(str::to_string);
        let _: &mut Self = self.set_parent_thread_id(clean_parent);
        for msg in self.get_mut_messages().iter_mut() {
            let _: &mut ConversationMessage = msg.set_is_streaming(false);
        }
        for call in self.get_mut_call_records().iter_mut() {
            if matches!(
                call.get_status(),
                AgentCallStatus::Running | AgentCallStatus::AwaitingApproval
            ) {
                let _: &mut AgentCallRecord = call.set_status(AgentCallStatus::Cancelled);
            }
        }
        let last_is_assistant: bool = self
            .get_messages()
            .last()
            .is_some_and(|m: &ConversationMessage| m.get_role() == ConversationRole::Assistant);
        let normalized_status: ThreadRunStatus = match self.get_last_run_status() {
            ThreadRunStatus::Running => {
                if last_is_assistant {
                    ThreadRunStatus::Completed
                } else {
                    ThreadRunStatus::Idle
                }
            }
            ThreadRunStatus::AwaitingApproval => ThreadRunStatus::Idle,
            other => other,
        };
        let _: &mut Self = self.set_last_run_status(normalized_status);
    }
}

impl PersistedConversationBundle {
    /// Serializes this bundle into JSON matching the `~/.euv-agent/threads.json` wire schema with call payloads bounded.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Encoded JSON text or serialization diagnostic.
    pub fn to_json_string(&self) -> Result<String, String> {
        let needs_truncation: bool =
            self.get_threads()
                .iter()
                .any(|thread: &ConversationThread| {
                    thread
                        .get_call_records()
                        .iter()
                        .any(|rec: &AgentCallRecord| {
                            rec.get_arguments_json().len()
                                > CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES
                                || rec.get_output_text().len()
                                    > CONVERSATION_PERSISTED_CALL_TEXT_MAX_BYTES
                        })
                });
        if !needs_truncation {
            return to_string(self).map_err(|err: Error| err.to_string());
        }
        let sanitized_threads: Vec<ConversationThread> = self
            .get_threads()
            .iter()
            .map(ConversationThread::sanitized_for_persistence)
            .collect();
        let bounded: Self = Self::new(
            self.get_version(),
            self.get_active_thread_id().clone(),
            sanitized_threads,
        );
        to_string(&bounded).map_err(|err: Error| err.to_string())
    }

    /// Deserializes a `threads.json` payload and normalizes every non-empty restored thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON text read from `threads.json`.
    /// - `&str` - Fallback timestamp string used when a thread omits timestamps.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Normalized bundle or JSON parse error.
    pub fn from_json_str(raw: &str, fallback_timestamp: &str) -> Result<Self, String> {
        let mut parsed: Self = from_str::<Self>(raw).map_err(|err: Error| err.to_string())?;
        if parsed.get_version() == 0 {
            let _: &mut Self = parsed.set_version(CONVERSATION_BUNDLE_VERSION);
        }
        let raw_threads: Vec<ConversationThread> = take(parsed.get_mut_threads());
        let mut normalized: Vec<ConversationThread> = Vec::with_capacity(raw_threads.len());
        for mut thread in raw_threads.into_iter() {
            if thread.get_id().trim().is_empty() {
                continue;
            }
            thread.normalize_restored(fallback_timestamp);
            normalized.push(thread);
        }
        let _: &mut Self = parsed.set_threads(normalized);
        Ok(parsed)
    }
}
