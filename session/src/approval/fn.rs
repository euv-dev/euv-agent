use super::*;

/// Checks whether `thread` contains an open [`DynamicUiBlock::ApprovalGate`] matching `approval_id`.
///
/// # Arguments
///
/// - `&ConversationThread` - Candidate thread to inspect.
/// - `&str` - Pending approval identifier.
///
/// # Returns
///
/// - `bool` - `true` when any thread-level or message-level dynamic block matches `approval_id`.
pub(crate) fn thread_has_approval_gate(thread: &ConversationThread, approval_id: &str) -> bool {
    let in_top: bool = thread
        .get_dynamic_blocks()
        .iter()
        .any(|b: &DynamicUiBlock| {
            matches!(
                b,
                DynamicUiBlock::ApprovalGate {
                    approval_id: bid, ..
                } if bid.as_str() == approval_id
            )
        });
    if in_top {
        return true;
    }
    thread
        .get_message_blocks()
        .values()
        .any(|list: &Vec<DynamicUiBlock>| {
            list.iter().any(|b: &DynamicUiBlock| {
                matches!(
                    b,
                    DynamicUiBlock::ApprovalGate {
                        approval_id: bid, ..
                    } if bid.as_str() == approval_id
                )
            })
        })
}

/// Formats an [`AgentRpcResponse`] returned by local or remote approval resolution into the wire JSON tool result string and updates the matching [`AgentCallRecord`] on `owner_thread`.
///
/// # Arguments
///
/// - `Option<&mut ConversationThread>` - Owning conversation thread whose call record should be updated.
/// - `Option<&LlmPendingApproval>` - Matching pending approval metadata when bound to a suspended LLM turn.
/// - `bool` - Whether the user approved (`true`) or denied (`false`) execution.
/// - `AgentRpcResponse` - Execution outcome returned by local [`AgentRuntimeEngine`] or remote peer bridge.
///
/// # Returns
///
/// - `(String, String)` - Tuple `(tool_result_json, summary_reason)`.
pub(crate) fn format_approval_rpc_response(
    owner_thread: Option<&mut ConversationThread>,
    pending_match: Option<&LlmPendingApproval>,
    approved: bool,
    resp: AgentRpcResponse,
) -> (String, String) {
    let (tool_json, status, duration_ms, output_text, summary_reason): (
        String,
        AgentCallStatus,
        u64,
        String,
        String,
    ) = match resp {
        AgentRpcResponse::CommandResult(outcome) => {
            let ok: bool = approved
                && outcome.get_verdict() == PermissionVerdict::Allow
                && outcome.get_exit_code() == 0;
            let st: AgentCallStatus = if ok {
                AgentCallStatus::Succeeded
            } else {
                AgentCallStatus::Failed
            };
            let json: String = if approved {
                ProviderStepResponse::format_command_outcome_tool_json(&outcome)
            } else {
                ProviderStepResponse::format_approval_denied_tool_json()
            };
            let out: String = if approved {
                format!(
                    "exit code: {} ({}ms)\n{}\n{}",
                    outcome.get_exit_code(),
                    outcome.get_duration_ms(),
                    outcome.get_stdout(),
                    outcome.get_stderr()
                )
            } else {
                MSG_APPROVAL_DENIED_BY_USER.to_string()
            };
            (json, st, outcome.get_duration_ms(), out, String::new())
        }
        AgentRpcResponse::FileWriteResult(outcome) => {
            let ok: bool = approved && outcome.get_verdict() == PermissionVerdict::Allow;
            let st: AgentCallStatus = if ok {
                AgentCallStatus::Succeeded
            } else {
                AgentCallStatus::Failed
            };
            let json: String = if approved {
                ProviderStepResponse::format_file_write_outcome_tool_json(&outcome)
            } else {
                ProviderStepResponse::format_approval_denied_tool_json()
            };
            let out: String = if approved {
                json.clone()
            } else {
                MSG_APPROVAL_DENIED_BY_USER.to_string()
            };
            (json, st, 0, out, String::new())
        }
        AgentRpcResponse::FilePreview(preview) => {
            let json: String = if approved {
                to_string(&preview).unwrap_or_else(|_: Error| preview.get_content().clone())
            } else {
                ProviderStepResponse::format_approval_denied_tool_json()
            };
            let st: AgentCallStatus = if approved {
                AgentCallStatus::Succeeded
            } else {
                AgentCallStatus::Failed
            };
            (json.clone(), st, 0, json, String::new())
        }
        AgentRpcResponse::DirectoryTree(tree) => {
            let json: String = if approved {
                to_string(&tree).unwrap_or_default()
            } else {
                ProviderStepResponse::format_approval_denied_tool_json()
            };
            let st: AgentCallStatus = if approved {
                AgentCallStatus::Succeeded
            } else {
                AgentCallStatus::Failed
            };
            (json.clone(), st, 0, json, String::new())
        }
        AgentRpcResponse::Error { code, message } => {
            let json: String = if approved {
                ProviderStepResponse::format_tool_error_json(&code, &message)
            } else {
                ProviderStepResponse::format_approval_denied_tool_json()
            };
            let reason: String = if approved {
                message.clone()
            } else {
                MSG_APPROVAL_DENIED_BY_USER.to_string()
            };
            (json, AgentCallStatus::Failed, 0, reason.clone(), reason)
        }
        _ => {
            let json: String = if approved {
                ProviderStepResponse::format_tool_error_json(
                    ERR_CODE_APPROVAL_EXEC_FAILED,
                    MSG_APPROVAL_CANCELLED_BEFORE_EXEC,
                )
            } else {
                ProviderStepResponse::format_approval_denied_tool_json()
            };
            let reason: String = if approved {
                MSG_APPROVAL_CANCELLED_BEFORE_EXEC.to_string()
            } else {
                MSG_APPROVAL_DENIED_BY_USER.to_string()
            };
            (json, AgentCallStatus::Failed, 0, reason.clone(), reason)
        }
    };
    if let (Some(thread), Some(pending)) = (owner_thread, pending_match) {
        let target_cid: &str = pending.get_tool_call_id().as_str();
        if !target_cid.is_empty()
            && let Some(rec) = thread
                .get_mut_call_records()
                .iter_mut()
                .find(|r: &&mut AgentCallRecord| r.get_id().as_str() == target_cid)
        {
            let _: &mut AgentCallRecord = rec
                .set_status(status)
                .set_duration_ms(duration_ms)
                .set_output_text(output_text);
        }
    }
    (tool_json, summary_reason)
}
