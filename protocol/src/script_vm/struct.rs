use super::*;

/// Zero-IO, fuel-bounded sandboxed micro-VM executing dynamic `LiveEuvApp` logic and 2D game/canvas draw scripts without client compilation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DynamicScriptVm;

/// Pre-parsed sandboxed script AST reusable across 60fps canvas draws and repeated event ticks without re-lexing or re-parsing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompiledScript {
    /// Original script source string used to guard against stale cache reuse if `code` is mutated in place.
    pub(crate) source: String,
    /// Parsed top-level statement sequence.
    pub(crate) stmts: Vec<ScriptStmt>,
    /// Total dense lexical local slot count assigned at compile time.
    pub(crate) local_count: usize,
}

/// Lock-free lazy cache storing a compiled [`CompiledScript`] on `DynamicLogicOp::RunScript` so repeated 60fps ticks skip lexing and parsing.
#[derive(Default)]
pub struct CompiledScriptCache {
    /// Lazily populated shared compiled script AST.
    pub(crate) cell: OnceLock<Arc<CompiledScript>>,
}

/// Structured outcome produced by executing one sandboxed script against a reactive state map.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct DynamicScriptExecResult {
    /// Mutated reactive application state map after script completion.
    pub(crate) next_state: BTreeMap<String, serde_json::Value>,
    /// Optional explicit return value emitted by `return expr;`.
    pub(crate) return_value: Option<serde_json::Value>,
    /// Optional live toast notification message emitted via `toast("...")`.
    pub(crate) toast_message: Option<String>,
    /// Vector draw commands produced when the script invoked `clear`/`rect`/`circle`/`line`/`text`.
    pub(crate) draw_commands: Vec<DynamicCanvas2dCommand>,
    /// Total VM instruction steps consumed during execution (always `<= SCRIPT_VM_MAX_STEPS`).
    #[get(type(copy))]
    pub(crate) steps_used: usize,
}

/// Recursive-descent parser cursor over a slice of [`ScriptToken`] values.
pub(crate) struct ScriptParser<'a> {
    /// Input token slice.
    pub(crate) tokens: &'a [ScriptToken],
    /// Current token read index.
    pub(crate) pos: usize,
    /// Current recursive nesting depth guard.
    pub(crate) depth: usize,
}

/// Mutable runtime execution frame holding bounded fuel, scoped locals, copy-on-write reactive state, borrowed event context, and canvas draw output.
pub(crate) struct ScriptExecEnv<'a> {
    /// Copy-on-write reactive state map (`state.*`), borrowed with zero cloning during read-only canvas draws.
    pub(crate) state: Cow<'a, BTreeMap<String, serde_json::Value>>,
    /// Immutable borrowed interaction event map (`event.*`).
    pub(crate) event: &'a BTreeMap<String, serde_json::Value>,
    /// Flat O(1) slot-indexed local variable storage allocated once per script invocation.
    pub(crate) locals: Vec<serde_json::Value>,
    /// Logical canvas dimensions `(width, height)`.
    pub(crate) canvas_size: (f32, f32),
    /// Accumulated 2D GPU vector draw commands.
    pub(crate) draw_commands: Vec<DynamicCanvas2dCommand>,
    /// Optional toast notice emitted via `toast(...)`.
    pub(crate) toast_message: Option<String>,
    /// Deterministic PRNG state for `rand()` / `rand_int(...)`.
    pub(crate) rng_state: u64,
    /// Consumed VM instruction fuel counter.
    pub(crate) steps: usize,
    /// Current execution nesting depth.
    pub(crate) depth: usize,
}
