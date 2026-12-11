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
