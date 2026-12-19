use super::*;

/// Maps a [`PluginHookKind`] into a canonical short audit span kind label.
///
/// # Arguments
///
/// - `PluginHookKind` - Lifecycle hook event kind.
///
/// # Returns
///
/// - `&'static str` - Canonical span kind string.
#[must_use]
pub(crate) fn hook_kind_label(kind: PluginHookKind) -> &'static str {
    match kind {
        PluginHookKind::OnSessionStart => SPAN_KIND_SESSION,
        PluginHookKind::PreCommandDispatch => SPAN_KIND_COMMAND,
        PluginHookKind::PreToolUse => SPAN_KIND_TOOL_START,
        PluginHookKind::PostToolUse => SPAN_KIND_TOOL_END,
    }
}

/// Truncates a raw hook payload string into a bounded single-line detail snippet.
///
/// # Arguments
///
/// - `&str` - Raw payload text.
///
/// # Returns
///
/// - `String` - Bounded single-line snippet.
#[must_use]
pub(crate) fn summarize_span_detail(raw: &str) -> String {
    let collapsed: String = raw.split_whitespace().collect::<Vec<&str>>().join(" ");
    if collapsed.chars().count() <= DETAIL_MAX_CHARS {
        return collapsed;
    }
    collapsed.chars().take(DETAIL_MAX_CHARS).collect()
}

/// Clamps an evaluation score without panicking on non-finite values or inverted bounds.
///
/// # Arguments
///
/// - `f32` - Candidate score value.
/// - `f32` - First bound, automatically ordered against the second bound.
/// - `f32` - Second bound, automatically ordered against the first bound.
///
/// # Returns
///
/// - `f32` - Finite clamped score; non-finite bounds fall back to the remaining finite bound or zero.
#[must_use]
pub(crate) fn clamp_eval_score(value: f32, bound_a: f32, bound_b: f32) -> f32 {
    let finite_a: Option<f32> = bound_a.is_finite().then_some(bound_a);
    let finite_b: Option<f32> = bound_b.is_finite().then_some(bound_b);
    let (lo, hi): (f32, f32) = match (finite_a, finite_b) {
        (Some(a), Some(b)) if a <= b => (a, b),
        (Some(a), Some(b)) => (b, a),
        (Some(a), None) | (None, Some(a)) => (a, a),
        (None, None) => (0.0, 0.0),
    };
    if value.is_nan() {
        lo
    } else if value.is_infinite() {
        if value.is_sign_positive() { hi } else { lo }
    } else {
        value.clamp(lo, hi)
    }
}

/// Converts recorded [`ReplaySpanRecord`] entries into normalized waterfall [`DynamicTraceSpan`] items.
///
/// # Arguments
///
/// - `&[ReplaySpanRecord]` - Ordered execution audit spans.
///
/// # Returns
///
/// - `Vec<DynamicTraceSpan>` - Normalized waterfall trace spans with offsets and widths in `0.0..=1.0`.
#[must_use]
pub(crate) fn build_execution_trace_spans(spans: &[ReplaySpanRecord]) -> Vec<DynamicTraceSpan> {
    if spans.is_empty() {
        return Vec::new();
    }
    let total_ms: f32 = spans
        .iter()
        .map(|s: &ReplaySpanRecord| {
            let raw: f32 = s.get_duration_ms();
            if raw.is_finite() { raw.max(1.0) } else { 1.0 }
        })
        .sum::<f32>()
        .max(1.0);
    let mut cursor_ms: f32 = 0.0;
    let mut out: Vec<DynamicTraceSpan> = Vec::with_capacity(spans.len());
    for span in spans.iter() {
        let raw_dur: f32 = span.get_duration_ms();
        let dur: f32 = if raw_dur.is_finite() {
            raw_dur.max(1.0)
        } else {
            1.0
        };
        let offset_frac: f32 = (cursor_ms / total_ms).clamp(0.0, 0.99);
        let max_width: f32 = (1.0 - offset_frac).max(0.001);
        let min_width: f32 = 0.04_f32.min(max_width);
        let width_frac: f32 = (dur / total_ms).clamp(min_width, max_width);
        cursor_ms += dur;
        let tone: DynamicTone = if !span.get_ok() {
            DynamicTone::Destructive
        } else if span.get_kind() == SPAN_KIND_TOOL_END {
            DynamicTone::Success
        } else {
            DynamicTone::Primary
        };
        out.push(DynamicTraceSpan::new(
            format!("{} {}", span.get_kind(), span.get_subject()),
            dur,
            offset_frac,
            width_frac,
            tone,
        ));
    }
    out
}

/// Computes `(mean_score, pass_rate_pct)` across recorded [`EvalScoreRecord`] runs.
///
/// # Arguments
///
/// - `&[EvalScoreRecord]` - Evaluation runs to summarize.
///
/// # Returns
///
/// - `(f32, f32)` - Mean score (`0.0..=100.0`) and pass rate percentage (`0.0..=100.0`).
#[must_use]
pub(crate) fn compute_eval_summary(evals: &[EvalScoreRecord]) -> (f32, f32) {
    if evals.is_empty() {
        return (0.0, 0.0);
    }
    let count_f32: f32 = evals.len() as f32;
    let sum_score: f32 = evals.iter().map(|e: &EvalScoreRecord| e.get_score()).sum();
    let passed_count: f32 = evals
        .iter()
        .filter(|e: &&EvalScoreRecord| e.get_passed())
        .count() as f32;
    (sum_score / count_f32, (passed_count / count_f32) * 100.0)
}

/// Returns `true` when an execution span represents a successful tool invocation eligible for verified experience indexing.
///
/// # Arguments
///
/// - `&str` - Recorded span kind label.
/// - `bool` - Whether the audited operation succeeded.
///
/// # Returns
///
/// - `bool` - `true` for successful `tool_start` or `tool_end` spans.
#[must_use]
pub(crate) fn is_verified_tool_span(kind: &str, ok: bool) -> bool {
    ok && (kind == SPAN_KIND_TOOL_END || kind == SPAN_KIND_TOOL_START)
}

/// Rebuilds the replay plugin's [`EngramMemoryIndex`] from currently retained successful tool spans and passing evals.
///
/// # Arguments
///
/// - `&[ReplaySpanRecord]` - Active retained execution spans.
/// - `&[EvalScoreRecord]` - Active retained evaluation scorecards.
///
/// # Returns
///
/// - `EngramMemoryIndex` - Synchronized verified experience memory index.
#[must_use]
pub(crate) fn rebuild_replay_engram_index(
    spans: &[ReplaySpanRecord],
    evals: &[EvalScoreRecord],
) -> EngramMemoryIndex {
    let mut index: EngramMemoryIndex = EngramMemoryIndex::new();
    for span in spans.iter() {
        if is_verified_tool_span(span.get_kind(), span.get_ok()) {
            let content: String = format!(
                "tool {} {}: {}",
                span.get_kind(),
                span.get_subject(),
                span.get_detail()
            );
            let _: Option<String> =
                index.observe_entry(span.get_id(), EXPERIENCE_TAG_TOOL, &content);
        }
    }
    for eval in evals.iter() {
        if eval.get_passed() {
            let content: String = format!(
                "eval {} passed ({:.1}): {}",
                eval.get_suite(),
                eval.get_score(),
                eval.get_note()
            );
            let _: Option<String> =
                index.observe_entry(eval.get_id(), EXPERIENCE_TAG_EVAL, &content);
        }
    }
    index
}
