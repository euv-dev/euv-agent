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

/// Compilation context accumulating reactive state and synthesized `@Action` handlers for a compiled OpenUI-Lang block.
#[derive(Default)]
pub(crate) struct OpenUiCompileCtx {
    /// Hoisted program bindings.
    pub(crate) bindings: BTreeMap<String, OpenUiExpr>,
    /// Initial reactive state map populated from `state = { ... }` or interactive controls.
    pub(crate) initial_state: BTreeMap<String, serde_json::Value>,
    /// Synthesized interactive handler pipelines keyed by deterministic action IDs.
    pub(crate) handlers: BTreeMap<String, Vec<DynamicLogicOp>>,
    /// Monotonic action counter generating stable `openui_act_N` handler IDs.
    pub(crate) next_action_id: usize,
    /// Whether compilation is running mid-stream (unresolved forward refs gracefully skip).
    pub(crate) streaming: bool,
}
