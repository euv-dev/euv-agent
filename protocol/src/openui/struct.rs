use super::*;

/// Zero-JSON line-oriented OpenUI-Lang streaming parser and compiler targeting native [`DynamicUiBlock::LiveEuvApp`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OpenUiLangParser;

/// Parsed OpenUI-Lang program holding hoisted statement bindings in declaration order and non-fatal diagnostics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenUiProgram {
    /// Entry identifier (`"root"` when declared, otherwise the first component statement identifier).
    pub(crate) entry_ident: String,
    /// Hoisted `identifier -> OpenUiExpr` bindings across all parsed lines.
    pub(crate) bindings: BTreeMap<String, OpenUiExpr>,
    /// Non-fatal parse or schema issues collected during streaming error recovery.
    pub(crate) problems: Vec<String>,
}

/// Recursive-descent cursor over an OpenUI-Lang statement token slice.
pub(crate) struct OpenUiTokenCursor<'a> {
    /// Immutable token slice for one statement.
    pub(crate) tokens: &'a [OpenUiToken],
    /// Current read cursor index.
    pub(crate) pos: usize,
}

/// Compilation context accumulating reactive state and synthesized `@Action` handlers for a compiled OpenUI-Lang block while borrowing hoisted bindings without cloning.
pub(crate) struct OpenUiCompileCtx<'a> {
    /// Borrowed hoisted program bindings.
    pub(crate) bindings: &'a BTreeMap<String, OpenUiExpr>,
    /// Initial reactive state map populated from `state = { ... }` or interactive controls.
    pub(crate) initial_state: BTreeMap<String, serde_json::Value>,
    /// Synthesized interactive handler pipelines keyed by deterministic action IDs.
    pub(crate) handlers: BTreeMap<String, Vec<DynamicLogicOp>>,
    /// Monotonic action counter generating stable `openui_act_N` handler IDs.
    pub(crate) next_action_id: usize,
    /// Whether compilation is running mid-stream (unresolved forward refs gracefully skip).
    pub(crate) streaming: bool,
}

/// Stateful O(delta) incremental OpenUI-Lang stream parser that consumes only newly appended bytes, accumulates hoisted bindings, and preserves the last valid compiled UI block across transient mid-stream errors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenUiStreamParser {
    /// Total accumulated UTF-8 byte length already ingested into `program` or `pending_line`.
    pub(crate) consumed_bytes: usize,
    /// Trailing partial line awaiting `\n` or final flush.
    pub(crate) pending_line: String,
    /// Current multi-line logical statement accumulator.
    pub(crate) cur_stmt: String,
    /// Active unclosed delimiter stack (`')'`, `']'`, `'}'`).
    pub(crate) delim_stack: Vec<char>,
    /// `true` while inside a triple-quoted `"""..."""` script literal.
    pub(crate) in_triple_quote: bool,
    /// Active single/double string quote delimiter.
    pub(crate) in_quote: Option<char>,
    /// `true` when the previous byte inside a quoted string was `\`.
    pub(crate) escaped: bool,
    /// Incrementally accumulated hoisted bindings and entry identifier.
    pub(crate) program: OpenUiProgram,
    /// Most recent valid compiled block preserved on transient mid-stream syntax errors.
    pub(crate) last_valid_block: Option<DynamicUiBlock>,
}
