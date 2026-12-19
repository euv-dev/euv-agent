use super::*;

#[test]
fn replay_eval_normalizes_nan_score_to_lower_bound() {
    let mut plugin: ReplayPlugin = ReplayPlugin::create();
    let record: EvalScoreRecord = plugin.record_eval("nan".to_string(), f32::NAN, String::new());
    assert_eq!(record.get_score(), 0.0);
    assert!(!record.get_passed());
}

#[test]
fn replay_eval_clamps_positive_infinity_to_upper_bound() {
    let mut plugin: ReplayPlugin = ReplayPlugin::create();
    let record: EvalScoreRecord = plugin.record_eval(
        "positive-infinity".to_string(),
        f32::INFINITY,
        String::new(),
    );
    assert_eq!(record.get_score(), 100.0);
    assert!(record.get_passed());
}

#[test]
fn replay_eval_clamps_negative_infinity_to_lower_bound() {
    let mut plugin: ReplayPlugin = ReplayPlugin::create();
    let record: EvalScoreRecord = plugin.record_eval(
        "negative-infinity".to_string(),
        f32::NEG_INFINITY,
        String::new(),
    );
    assert_eq!(record.get_score(), 0.0);
    assert!(!record.get_passed());
}

#[test]
fn replay_eval_score_clamp_handles_normal_and_inverted_bounds() {
    assert_eq!(clamp_eval_score(50.0, 0.0, 100.0), 50.0);
    assert_eq!(clamp_eval_score(150.0, 0.0, 100.0), 100.0);
    assert_eq!(clamp_eval_score(-1.0, 0.0, 100.0), 0.0);
    assert_eq!(clamp_eval_score(50.0, 100.0, 0.0), 50.0);
    assert_eq!(clamp_eval_score(150.0, 100.0, 0.0), 100.0);
    assert_eq!(clamp_eval_score(-1.0, 100.0, 0.0), 0.0);
}

#[test]
fn replay_eval_score_clamp_normalizes_non_finite_values() {
    assert_eq!(clamp_eval_score(f32::NAN, 0.0, 100.0), 0.0);
    assert_eq!(clamp_eval_score(f32::INFINITY, 0.0, 100.0), 100.0);
    assert_eq!(clamp_eval_score(f32::NEG_INFINITY, 0.0, 100.0), 0.0);
    assert_eq!(clamp_eval_score(f32::NAN, 100.0, 0.0), 0.0);
    assert_eq!(clamp_eval_score(f32::INFINITY, 100.0, 0.0), 100.0);
    assert_eq!(clamp_eval_score(f32::NEG_INFINITY, 100.0, 0.0), 0.0);
}

#[test]
fn replay_eval_score_clamp_normalizes_non_finite_bounds() {
    assert_eq!(clamp_eval_score(5.0, f32::NAN, 10.0), 10.0);
    assert_eq!(clamp_eval_score(5.0, 0.0, f32::NAN), 0.0);
    assert_eq!(clamp_eval_score(5.0, f32::NAN, f32::NAN), 0.0);
    assert_eq!(clamp_eval_score(5.0, f32::INFINITY, 10.0), 10.0);
    assert_eq!(clamp_eval_score(5.0, 0.0, f32::NEG_INFINITY), 0.0);
    assert_eq!(clamp_eval_score(5.0, f32::NEG_INFINITY, f32::INFINITY), 0.0);
}

#[test]
fn replay_verified_experience_indexes_passing_evals_and_successful_tool_spans() {
    let mut plugin: ReplayPlugin = ReplayPlugin::create();
    let _: EvalScoreRecord = plugin.record_eval(
        "memory_grounding".to_string(),
        94.0,
        "Verified CJK and English recall precision".to_string(),
    );
    let _: EvalScoreRecord = plugin.record_eval(
        "broken_timeout_suite".to_string(),
        32.0,
        "Failed broken timeout experiment".to_string(),
    );
    plugin.record_span(
        SPAN_KIND_TOOL_END,
        "deepsearch_workspace",
        "indexed sparse workspace files cleanly",
        14.0,
        true,
    );
    plugin.record_span(
        SPAN_KIND_TOOL_END,
        "failed_tool_probe",
        "failed_crash_token_xyz",
        9.0,
        false,
    );
    let eval_hits: Vec<EngramRecallHit> =
        plugin.recall_verified_experience("CJK English recall precision", 3);
    assert!(!eval_hits.is_empty());
    assert!(eval_hits.iter().any(
        |hit: &EngramRecallHit| hit.get_text().contains("memory_grounding")
            && hit.get_tag() == EXPERIENCE_TAG_EVAL
    ));
    assert!(
        !eval_hits
            .iter()
            .any(|hit: &EngramRecallHit| hit.get_text().contains("broken_timeout_suite"))
    );
    let tool_hits: Vec<EngramRecallHit> =
        plugin.recall_verified_experience("deepsearch_workspace sparse files", 3);
    assert!(!tool_hits.is_empty());
    assert!(tool_hits.iter().any(|hit: &EngramRecallHit| {
        hit.get_text().contains("deepsearch_workspace") && hit.get_tag() == EXPERIENCE_TAG_TOOL
    }));
    assert!(
        !tool_hits
            .iter()
            .any(|hit: &EngramRecallHit| hit.get_text().contains("failed_crash_token_xyz"))
    );
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut host: PluginHostContext =
        PluginHostContext::create(env::temp_dir(), PermissionMode::default(), exec);
    let replay_cmd: PluginCommandRequest = PluginCommandRequest::new(
        CMD_REPLAY.to_string(),
        "deepsearch".to_string(),
        "/replay deepsearch".to_string(),
    );
    let replay_res: PluginCommandResult = plugin.handle_command(&replay_cmd, &mut host).unwrap();
    assert!(replay_res.get_ok());
    let has_exp_callout: bool = replay_res
        .get_blocks()
        .iter()
        .any(|block: &DynamicUiBlock| {
            matches!(
                block,
                DynamicUiBlock::Callout { title, description, .. }
                    if title == CALLOUT_VERIFIED_EXPERIENCE_TITLE && !description.is_empty()
            )
        });
    assert!(has_exp_callout);
    let summary_req: PluginToolCallRequest =
        PluginToolCallRequest::new(TOOL_REPLAY_SUMMARY.to_string(), "{}".to_string());
    let summary_res: PluginToolCallResult =
        plugin.handle_tool_call(&summary_req, &mut host).unwrap();
    assert!(summary_res.get_ok());
    let parsed_spans: Vec<ReplaySpanRecord> = from_str(summary_res.get_output()).unwrap();
    assert_eq!(parsed_spans.len(), 2);
    let summary_has_exp: bool = summary_res
        .get_blocks()
        .iter()
        .any(|block: &DynamicUiBlock| {
            matches!(
                block,
                DynamicUiBlock::Callout { title, .. } if title == CALLOUT_VERIFIED_EXPERIENCE_TITLE
            )
        });
    assert!(summary_has_exp);
    let clear_spans: PluginCommandRequest = PluginCommandRequest::new(
        CMD_REPLAY.to_string(),
        SUBCMD_REPLAY_CLEAR.to_string(),
        "/replay clear".to_string(),
    );
    let _: PluginCommandResult = plugin.handle_command(&clear_spans, &mut host).unwrap();
    let clear_evals: PluginCommandRequest = PluginCommandRequest::new(
        CMD_EVALS.to_string(),
        SUBCMD_REPLAY_CLEAR.to_string(),
        "/evals clear".to_string(),
    );
    let _: PluginCommandResult = plugin.handle_command(&clear_evals, &mut host).unwrap();
    assert!(
        plugin
            .recall_verified_experience("memory_grounding", 3)
            .is_empty()
    );
}
