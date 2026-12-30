use super::*;

/// Approval registration, lookup, pre-YOLO sandbox restore, and execution/resume coordination for [`ApprovalCoordinator`].
impl ApprovalCoordinator {
    /// Creates an empty [`ApprovalCoordinator`].
    ///
    /// # Returns
    ///
    /// - `Self` - New coordinator with no pending approvals or saved sandbox policies.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or replaces a suspended tool-approval turn owned by `state.get_thread_id()`.
    ///
    /// # Arguments
    ///
    /// - `PendingToolResumeState` - Suspended LLM conversation and pending approvals list.
    pub fn register_suspended_turn(&mut self, state: PendingToolResumeState) {
        let tid: String = state.get_thread_id().clone();
        if tid.trim().is_empty() || state.get_pending().is_empty() {
            return;
        }
        let Self {
            pending_resumes, ..
        } = self;
        let _: Option<PendingToolResumeState> = pending_resumes.insert(tid, state);
    }

    /// Clears any suspended tool-approval turn tracked for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    pub fn clear_thread(&mut self, thread_id: &str) {
        let Self {
            pending_resumes, ..
        } = self;
        let _: Option<PendingToolResumeState> = pending_resumes.remove(thread_id);
    }

    /// Lists every currently pending approval across all conversation threads as `(thread_id, approval)` pairs.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, LlmPendingApproval)>` - Ordered pending approvals across all threads.
    #[must_use]
    pub fn pending_approvals_all(&self) -> Vec<(String, LlmPendingApproval)> {
        let Self {
            pending_resumes, ..
        } = self;
        let mut out: Vec<(String, LlmPendingApproval)> = Vec::new();
        for (tid, st) in pending_resumes.iter() {
            for item in st.get_pending().iter() {
                out.push((tid.clone(), item.clone()));
            }
        }
        out
    }

    /// Lists all pending approvals currently awaiting confirmation on `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmPendingApproval>` - Pending approvals owned by `thread_id`.
    #[must_use]
    pub fn pending_approvals_for_thread(&self, thread_id: &str) -> Vec<LlmPendingApproval> {
        let Self {
            pending_resumes, ..
        } = self;
        pending_resumes
            .get(thread_id)
            .map(|st: &PendingToolResumeState| st.get_pending().clone())
            .unwrap_or_default()
    }

    /// Returns a reference to the suspended [`PendingToolResumeState`] for `thread_id`, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&PendingToolResumeState>` - Suspended resume state when present.
    #[must_use]
    pub fn pending_resume_for_thread(&self, thread_id: &str) -> Option<&PendingToolResumeState> {
        let Self {
            pending_resumes, ..
        } = self;
        pending_resumes.get(thread_id)
    }

    /// Finds the conversation thread identifier that owns `approval_id` across suspended turns and persisted thread `ApprovalGate` blocks.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier (`apr-...`).
    /// - `&[ConversationThread]` - Loaded conversation threads to scan for open approval gates.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Owning conversation thread identifier when found.
    #[must_use]
    pub fn find_owner_thread(
        &self,
        approval_id: &str,
        threads: &[ConversationThread],
    ) -> Option<String> {
        let Self {
            pending_resumes, ..
        } = self;
        if let Some(tid) =
            pending_resumes
                .iter()
                .find_map(|(tid, st): (&String, &PendingToolResumeState)| {
                    if st.get_pending().iter().any(|item: &LlmPendingApproval| {
                        item.get_approval_id().as_str() == approval_id
                    }) {
                        Some(tid.clone())
                    } else {
                        None
                    }
                })
        {
            return Some(tid);
        }
        threads
            .iter()
            .find(|t: &&ConversationThread| thread_has_approval_gate(t, approval_id))
            .map(|t: &ConversationThread| t.get_id().clone())
    }

    /// Saves the pre-YOLO [`SandboxPolicy`] for `thread_id` if one is not already stored, ensuring nested YOLO activations do not overwrite the original policy.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    /// - `SandboxPolicy` - Active sandbox policy captured immediately before entering YOLO mode.
    pub fn save_pre_yolo_sandbox(&mut self, thread_id: &str, policy: SandboxPolicy) {
        let Self {
            pre_yolo_sandbox_modes,
            ..
        } = self;
        if !pre_yolo_sandbox_modes.contains_key(thread_id) {
            let _: Option<SandboxPolicy> =
                pre_yolo_sandbox_modes.insert(thread_id.to_string(), policy);
        }
    }

    /// Pops and returns the saved pre-YOLO [`SandboxPolicy`] for `thread_id` when leaving YOLO mode.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<SandboxPolicy>` - Previously saved pre-YOLO sandbox policy, if any.
    pub fn restore_pre_yolo_sandbox(&mut self, thread_id: &str) -> Option<SandboxPolicy> {
        let Self {
            pre_yolo_sandbox_modes,
            ..
        } = self;
        pre_yolo_sandbox_modes.remove(thread_id)
    }

    /// Resolves `approval_id` against the local [`AgentRuntimeEngine`] or `remote_peer`, supports one-shot `bypass_sandbox` escalation, updates the owning thread, and returns whether the suspended turn is ready to resume.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier (`apr-...`).
    /// - `(bool, bool, bool)` - Decision tuple `(approved, switch_to_yolo, bypass_sandbox)`.
    /// - `&AgentRuntimeEngine` - Active local runtime engine.
    /// - `Option<&PairedPcProfile>` - Paired remote PC profile when the owning thread targets a remote host.
    /// - `&mut [ConversationThread]` - Mutable conversation threads slice updated with pruned approval gates and call record statuses.
    ///
    /// # Returns
    ///
    /// - `Result<ApprovalResolutionOutcome, String>` - Structured approval outcome (`NotFound`, `Denied`, `StillWaiting`, or `ReadyToResume`).
    pub fn resolve_approval(
        &mut self,
        approval_id: &str,
        decision: (bool, bool, bool),
        engine: &AgentRuntimeEngine,
        remote_peer: Option<&PairedPcProfile>,
        threads: &mut [ConversationThread],
    ) -> Result<ApprovalResolutionOutcome, String> {
        let (approved, switch_to_yolo, bypass_sandbox): (bool, bool, bool) = decision;
        let owner_tid_opt: Option<String> = self.find_owner_thread(approval_id, threads);
        let pending_match: Option<LlmPendingApproval> =
            owner_tid_opt.as_deref().and_then(|tid: &str| {
                self.pending_resume_for_thread(tid)
                    .and_then(|st: &PendingToolResumeState| {
                        st.get_pending()
                            .iter()
                            .find(|item: &&LlmPendingApproval| {
                                item.get_approval_id().as_str() == approval_id
                            })
                            .cloned()
                    })
            });
        let engine_has_pending: bool = engine
            .permission_policy_snapshot()
            .get_pending()
            .iter()
            .any(|p: &PendingApproval| p.get_id().as_str() == approval_id);
        if owner_tid_opt.is_none() && !engine_has_pending && remote_peer.is_none() {
            return Ok(ApprovalResolutionOutcome::NotFound);
        }
        let owner_tid: String = owner_tid_opt.unwrap_or_default();
        if let Some(owner_thread) = threads
            .iter_mut()
            .find(|t: &&mut ConversationThread| t.get_id().as_str() == owner_tid.as_str())
        {
            WireHistoryBuilder::prune_approval_gates_from_thread(owner_thread, approval_id);
        }
        let rpc_resp: AgentRpcResponse = if let Some(peer) = remote_peer {
            let req: RemoteApprovalResolveRequest = RemoteApprovalResolveRequest::new(
                approval_id.to_string(),
                approved,
                approved && switch_to_yolo,
            );
            let client: PeerBridgeClient =
                PeerBridgeClient::new(peer.get_endpoint_url().clone(), peer.get_token().clone());
            match client.resolve_remote_approval(&req) {
                Ok(resp) => resp,
                Err(message) => AgentRpcResponse::Error {
                    code: ERR_CODE_APPROVAL_EXEC_FAILED.to_string(),
                    message,
                },
            }
        } else {
            let saved_sandbox: Option<SandboxPolicy> =
                if approved && bypass_sandbox && !switch_to_yolo {
                    let prev: SandboxPolicy = engine.sandbox_engine().policy();
                    let ws: PathBuf = engine.workspace_root();
                    engine.set_sandbox_policy(SandboxPolicy::full_access_confirmed(ws));
                    Some(prev)
                } else {
                    None
                };
            let resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
                approval_id: approval_id.to_string(),
                approve: approved,
                switch_to_yolo: approved && switch_to_yolo,
            });
            if let Some(prev_policy) = saved_sandbox {
                engine.set_sandbox_policy(prev_policy);
            }
            resp
        };
        let owner_thread_mut: Option<&mut ConversationThread> = threads
            .iter_mut()
            .find(|t: &&mut ConversationThread| t.get_id().as_str() == owner_tid.as_str());
        let (tool_result_json, summary_reason): (String, String) = format_approval_rpc_response(
            owner_thread_mut,
            pending_match.as_ref(),
            approved,
            rpc_resp,
        );
        if !approved {
            let Self {
                pending_resumes, ..
            } = self;
            if let Some(mut state) = pending_resumes.remove(&owner_tid) {
                if let Some(pos) =
                    state
                        .get_pending()
                        .iter()
                        .position(|item: &LlmPendingApproval| {
                            item.get_approval_id().as_str() == approval_id
                        })
                {
                    let matched: LlmPendingApproval = state.get_mut_pending().remove(pos);
                    let mut tool_msg: LlmChatMessage =
                        LlmChatMessage::new(LlmMessageRole::Tool, tool_result_json);
                    let _: &mut LlmChatMessage = tool_msg
                        .set_tool_call_id(matched.get_tool_call_id().clone())
                        .set_tool_name(matched.get_tool_name().clone());
                    state.get_mut_convo().push(tool_msg);
                }
                if !state.get_pending().is_empty() {
                    let _: Option<PendingToolResumeState> =
                        pending_resumes.insert(owner_tid.clone(), state);
                }
            }
            let reason: String = if summary_reason.trim().is_empty() {
                MSG_APPROVAL_DENIED_BY_USER.to_string()
            } else {
                summary_reason
            };
            return Ok(ApprovalResolutionOutcome::Denied {
                thread_id: owner_tid,
                approval_id: approval_id.to_string(),
                reason,
            });
        }
        let Self {
            pending_resumes, ..
        } = self;
        let Some(mut state) = pending_resumes.remove(&owner_tid) else {
            return Ok(ApprovalResolutionOutcome::StillWaiting {
                thread_id: owner_tid,
                remaining: 0,
            });
        };
        if let Some(pos) = state
            .get_pending()
            .iter()
            .position(|item: &LlmPendingApproval| item.get_approval_id().as_str() == approval_id)
        {
            let matched: LlmPendingApproval = state.get_mut_pending().remove(pos);
            let mut tool_msg: LlmChatMessage =
                LlmChatMessage::new(LlmMessageRole::Tool, tool_result_json);
            let _: &mut LlmChatMessage = tool_msg
                .set_tool_call_id(matched.get_tool_call_id().clone())
                .set_tool_name(matched.get_tool_name().clone());
            state.get_mut_convo().push(tool_msg);
        }
        if state.get_pending().is_empty() {
            ProviderStepResponse::ensure_complete_trailing_tool_results(state.get_mut_convo());
            Ok(ApprovalResolutionOutcome::ReadyToResume {
                thread_id: owner_tid,
                convo: state.get_convo().clone(),
            })
        } else {
            let remaining: usize = state.get_pending().len();
            let _: Option<PendingToolResumeState> =
                pending_resumes.insert(owner_tid.clone(), state);
            Ok(ApprovalResolutionOutcome::StillWaiting {
                thread_id: owner_tid,
                remaining,
            })
        }
    }
}
