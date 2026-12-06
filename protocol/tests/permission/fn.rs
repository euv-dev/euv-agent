use super::*;

#[test]
fn permission_policy_supports_all_modes_and_yolo_promotion() {
    let mut policy: PermissionPolicy = PermissionPolicy::with_mode(PermissionMode::PlanReadOnly);
    let (v_read, a_read): (PermissionVerdict, Option<String>) = policy.evaluate(
        OperationCategory::ReadWorkspace,
        "src/lib.rs",
        "pc",
        "12:00",
    );
    assert_eq!(v_read, PermissionVerdict::Allow);
    assert!(a_read.is_none());
    let (v_edit, _): (PermissionVerdict, Option<String>) =
        policy.evaluate(OperationCategory::EditFile, "src/lib.rs", "pc", "12:00");
    assert_eq!(v_edit, PermissionVerdict::Deny);
    policy.switch_mode(PermissionMode::AskAlways);
    let (v_exec, a_exec): (PermissionVerdict, Option<String>) = policy.evaluate(
        OperationCategory::ShellMutating,
        "cargo test",
        "mobile",
        "12:01",
    );
    assert_eq!(v_exec, PermissionVerdict::RequireApproval);
    let approval_id: String = a_exec.unwrap();
    let resolved: Option<PendingApproval> = policy.resolve_pending(&approval_id, true);
    assert!(resolved.is_some());
    assert_eq!(policy.get_mode(), PermissionMode::Yolo);
    assert!(policy.get_yolo_confirmed());
    let (v_yolo, a_yolo): (PermissionVerdict, Option<String>) = policy.evaluate(
        OperationCategory::ShellMutating,
        "git clone https://example.com/repo.git",
        "mobile",
        "12:02",
    );
    assert_eq!(v_yolo, PermissionVerdict::Allow);
    assert!(a_yolo.is_none());
    assert_eq!(policy.get_audit_log().len(), 4);
}

#[test]
fn permission_modes_translate_to_mainstream_agent_cli_flags() {
    let claude_yolo: Vec<String> = PermissionMode::Yolo.to_cli_flags(AgentHarnessKind::ClaudeCode);
    assert!(claude_yolo.contains(&FLAG_CLAUDE_DANGEROUS_SKIP.to_string()));
    let codex_yolo: Vec<String> = PermissionMode::Yolo.to_cli_flags(AgentHarnessKind::Codex);
    assert_eq!(codex_yolo, vec![FLAG_CODEX_DANGEROUS_BYPASS.to_string()]);
    let gemini_yolo: Vec<String> = PermissionMode::Yolo.to_cli_flags(AgentHarnessKind::GeminiCli);
    assert!(gemini_yolo.contains(&FLAG_YOLO.to_string()));
    let agy_yolo: Vec<String> = PermissionMode::Yolo.to_cli_flags(AgentHarnessKind::Antigravity);
    assert_eq!(agy_yolo, vec![FLAG_YOLO.to_string()]);
    assert_eq!(
        PermissionMode::from_str_loose("--dangerously-skip-permissions"),
        Some(PermissionMode::Yolo)
    );
    assert_eq!(
        PermissionMode::from_str_loose("acceptEdits"),
        Some(PermissionMode::AcceptEdits)
    );
}
