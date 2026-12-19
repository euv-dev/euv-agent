/// Maximum number of execution audit spans retained in the replay ring ledger.
pub const MAX_REPLAY_SPANS: usize = 256;

/// Minimum passing percentage score for an agent evaluation run.
pub const EVAL_PASS_THRESHOLD: f32 = 70.0;

pub(crate) const REPLAY_NAME: &str = "Session Replay & Evals";
pub(crate) const REPLAY_DESC: &str =
    "Execution audit ledger, turn/tool/plugin trace replay, and agent evaluation scorecards.";
pub(crate) const REPLAY_ICON: &str = "activity";
pub(crate) const REPLAY_VIEW_TITLE: &str = "Replay";
pub(crate) const CMD_REPLAY: &str = "/replay";
pub(crate) const CMD_REPLAY_USAGE: &str = "/replay [filter|clear]";
pub(crate) const CMD_REPLAY_DESC: &str =
    "Inspect the execution audit ledger and trace waterfall for commands and tool calls.";
pub(crate) const CMD_EVALS: &str = "/evals";
pub(crate) const CMD_EVALS_USAGE: &str = "/evals [add <suite> <score> [note] | clear]";
pub(crate) const CMD_EVALS_DESC: &str = "Inspect or record agent evaluation scores and pass rates.";
pub(crate) const TOOL_REPLAY_SUMMARY: &str = "replay_summary";
pub(crate) const TOOL_REPLAY_SUMMARY_DESC: &str =
    "Return execution audit span counts and recent trace summary.";
pub(crate) const TOOL_EVAL_RECORD: &str = "eval_record";
pub(crate) const TOOL_EVAL_RECORD_DESC: &str =
    "Record an agent evaluation suite score (0..100) into the replay ledger.";
pub(crate) const SCHEMA_EVAL_RECORD: &str = r#"{"type":"object","properties":{"suite":{"type":"string"},"score":{"type":"number"},"note":{"type":"string"}},"required":["suite","score"]}"#;
pub(crate) const SUBCMD_REPLAY_CLEAR: &str = "clear";
pub(crate) const SUBCMD_EVALS_ADD: &str = "add";
pub(crate) const SPAN_KIND_SESSION: &str = "session";
pub(crate) const SPAN_KIND_COMMAND: &str = "command";
pub(crate) const SPAN_KIND_TOOL_START: &str = "tool_start";
pub(crate) const SPAN_KIND_TOOL_END: &str = "tool_end";
pub(crate) const EVAL_ID_PREFIX: &str = "eval-";
pub(crate) const SPAN_ID_PREFIX: &str = "span-";
pub(crate) const METRIC_REPLAY_TITLE: &str = "Execution Audit Ledger";
pub(crate) const METRIC_EVALS_TITLE: &str = "Agent Evals Scorecard";
pub(crate) const TRACE_REPLAY_TITLE: &str = "Session Execution Waterfall";
pub(crate) const TABLE_REPLAY_TITLE: &str = "Recorded Execution Spans";
pub(crate) const TABLE_EVALS_TITLE: &str = "Evaluation Runs";
pub(crate) const LABEL_TOTAL_SPANS: &str = "Audit Spans";
pub(crate) const LABEL_COMMANDS: &str = "Commands";
pub(crate) const LABEL_TOOL_CALLS: &str = "Tool Spans";
pub(crate) const LABEL_SUCCESS_RATE: &str = "Success Rate";
pub(crate) const LABEL_EVAL_RUNS: &str = "Eval Runs";
pub(crate) const LABEL_MEAN_SCORE: &str = "Mean Score";
pub(crate) const LABEL_PASS_RATE: &str = "Pass Rate";
pub(crate) const LABEL_EVAL_STATUS: &str = "Eval Status";
pub(crate) const DELTA_LEDGER: &str = "Recorded";
pub(crate) const DELTA_DISPATCHED: &str = "Dispatched";
pub(crate) const DELTA_HOOKED: &str = "Hooked";
pub(crate) const DELTA_HEALTH: &str = "Audit";
pub(crate) const DELTA_SCORECARD: &str = "Scorecard";
pub(crate) const DELTA_AVERAGE: &str = "0-100";
pub(crate) const DELTA_THRESHOLD: &str = ">= 70%";
pub(crate) const DELTA_GATE: &str = "Gate";
pub(crate) const STATUS_PASSING: &str = "PASS";
pub(crate) const STATUS_DEGRADED: &str = "NEEDS REVIEW";
pub(crate) const STATUS_EMPTY: &str = "NO RUNS";
pub(crate) const COL_SPAN_ID: &str = "Span";
pub(crate) const COL_SPAN_KIND: &str = "Kind";
pub(crate) const COL_SPAN_SUBJECT: &str = "Subject";
pub(crate) const COL_SPAN_DURATION: &str = "Duration";
pub(crate) const COL_SPAN_STATUS: &str = "Status";
pub(crate) const COL_EVAL_ID: &str = "Eval ID";
pub(crate) const COL_EVAL_SUITE: &str = "Suite";
pub(crate) const COL_EVAL_SCORE: &str = "Score";
pub(crate) const COL_EVAL_VERDICT: &str = "Verdict";
pub(crate) const COL_EVAL_NOTE: &str = "Note";
pub(crate) const VERDICT_PASS: &str = "PASS";
pub(crate) const VERDICT_FAIL: &str = "FAIL";
pub(crate) const SPAN_STATUS_OK: &str = "OK";
pub(crate) const SPAN_STATUS_ERR: &str = "ERR";
pub(crate) const CALLOUT_REPLAY_TITLE: &str = "Session Replay & Evals";
pub(crate) const DEFAULT_EVAL_NOTE: &str = "Recorded via /evals";
pub(crate) const REPLAY_CLEARED_MSG: &str = "Audit ledger cleared. Ready to capture new spans.";
pub(crate) const JSON_KEY_SUITE: &str = "suite";
pub(crate) const JSON_KEY_SCORE: &str = "score";
pub(crate) const JSON_KEY_NOTE: &str = "note";
pub(crate) const DEFAULT_SPAN_DURATION_MS: f32 = 12.0;
pub(crate) const DETAIL_MAX_CHARS: usize = 96;
pub(crate) const EXPERIENCE_TAG_EVAL: &str = "verified_eval";
pub(crate) const EXPERIENCE_TAG_TOOL: &str = "verified_tool";
pub(crate) const CALLOUT_VERIFIED_EXPERIENCE_TITLE: &str = "Verified Experience Citations";
pub(crate) const JSON_KEY_REPLAY_QUERY: &str = "query";
pub(crate) const MAX_EXPERIENCE_CITATIONS: usize = 3;
pub(crate) const EXPERIENCE_JOIN_SEP: &str = " | ";
pub(crate) const EXPERIENCE_FALLBACK_CUE: &str = "verified";
pub(crate) const EXPERIENCE_CONFIDENCE_DIVISOR: u16 = 100;
