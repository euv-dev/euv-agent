/// Maximum permitted script source length in UTF-8 bytes for a single sandboxed script block.
pub const SCRIPT_VM_MAX_SOURCE_BYTES: usize = 32_768;

/// Maximum permitted instruction steps per sandboxed script execution (prevents infinite loops).
pub const SCRIPT_VM_MAX_STEPS: usize = 20_000;

/// Maximum permitted AST / call nesting depth inside the sandboxed script VM.
pub const SCRIPT_VM_MAX_DEPTH: usize = 32;

/// Maximum permitted array or object collection length created or mutated inside the sandboxed script VM.
pub const SCRIPT_VM_MAX_COLLECTION_LEN: usize = 4_096;

/// Maximum permitted 2D vector draw commands emitted by one frame of a sandboxed canvas draw script.
pub const SCRIPT_VM_MAX_DRAW_CMDS: usize = 2_048;

/// Default canvas logical width passed to sandboxed draw scripts when caller omits bounds.
pub(crate) const SCRIPT_VM_DEFAULT_CANVAS_W: f32 = 400.0;

/// Default canvas logical height passed to sandboxed draw scripts when caller omits bounds.
pub(crate) const SCRIPT_VM_DEFAULT_CANVAS_H: f32 = 280.0;

/// Default font size for canvas `text(...)` draw calls when omitted.
pub(crate) const SCRIPT_VM_DEFAULT_TEXT_SIZE: f32 = 14.0;

/// Default stroke width for canvas `line(...)` and `*_stroke(...)` draw calls when omitted.
pub(crate) const SCRIPT_VM_DEFAULT_STROKE_W: f32 = 2.0;

/// Maximum permitted `for` range iterations in a single loop statement.
pub(crate) const SCRIPT_VM_MAX_RANGE_SPAN: i64 = 4_096;

/// Reserved root identifier bound to the live reactive application state map.
pub(crate) const SCRIPT_IDENT_STATE: &str = "state";

/// Reserved root identifier bound to the immutable current interaction event object.
pub(crate) const SCRIPT_IDENT_EVENT: &str = "event";

/// Reserved identifier holding the canvas logical width inside draw/event scripts.
pub(crate) const SCRIPT_IDENT_WIDTH: &str = "width";

/// Reserved identifier holding the canvas logical height inside draw/event scripts.
pub(crate) const SCRIPT_IDENT_HEIGHT: &str = "height";

/// Reserved hidden state key storing the deterministic PRNG seed for `rand()` / `rand_int(...)`.
pub(crate) const SCRIPT_STATE_RNG_KEY: &str = "_vm_rng";

/// Initial non-zero PRNG seed used when `_vm_rng` is absent.
pub(crate) const SCRIPT_DEFAULT_RNG_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// Error returned when a script exceeds `SCRIPT_VM_MAX_SOURCE_BYTES`.
pub(crate) const ERR_SCRIPT_SOURCE_TOO_LARGE: &str = "script source exceeds sandbox byte limit";

/// Error returned when a script exhausts `SCRIPT_VM_MAX_STEPS`.
pub(crate) const ERR_SCRIPT_STEP_LIMIT: &str = "script exceeded sandbox step budget";

/// Error returned when a script exceeds `SCRIPT_VM_MAX_DEPTH`.
pub(crate) const ERR_SCRIPT_DEPTH_LIMIT: &str = "script exceeded sandbox nesting depth";

/// Error returned when a script attempts to grow a collection beyond `SCRIPT_VM_MAX_COLLECTION_LEN`.
pub(crate) const ERR_SCRIPT_COLLECTION_LIMIT: &str =
    "script exceeded sandbox collection size limit";

/// Error returned when an unterminated string literal is encountered during lexing.
pub(crate) const ERR_SCRIPT_UNTERMINATED_STR: &str = "unterminated string literal in script";

/// Error returned when an unexpected end of script token stream is reached.
pub(crate) const ERR_SCRIPT_UNEXPECTED_EOF: &str = "unexpected end of script";

/// Error returned on division or modulo by zero inside sandboxed arithmetic.
pub(crate) const ERR_SCRIPT_DIV_ZERO: &str = "division by zero in script";

/// Keyword `let` declaring a scoped local variable.
pub(crate) const KW_LET: &str = "let";

/// Keyword `if` opening a conditional branch.
pub(crate) const KW_IF: &str = "if";

/// Keyword `else` opening a fallback branch.
pub(crate) const KW_ELSE: &str = "else";

/// Keyword `while` opening a bounded conditional loop.
pub(crate) const KW_WHILE: &str = "while";

/// Keyword `for` opening a bounded iteration loop.
pub(crate) const KW_FOR: &str = "for";

/// Keyword `in` separating the loop variable and iterable expression.
pub(crate) const KW_IN: &str = "in";

/// Keyword `break` exiting the innermost loop.
pub(crate) const KW_BREAK: &str = "break";

/// Keyword `continue` advancing the innermost loop.
pub(crate) const KW_CONTINUE: &str = "continue";

/// Keyword `return` exiting script execution with an optional value.
pub(crate) const KW_RETURN: &str = "return";

/// Keyword `true` literal.
pub(crate) const KW_TRUE: &str = "true";

/// Keyword `false` literal.
pub(crate) const KW_FALSE: &str = "false";

/// Keyword `null` literal.
pub(crate) const KW_NULL: &str = "null";

/// Builtin function returning collection or string length.
pub(crate) const FN_LEN: &str = "len";

/// Builtin function appending a value to an array.
pub(crate) const FN_PUSH: &str = "push";

/// Builtin function popping the last element from an array.
pub(crate) const FN_POP: &str = "pop";

/// Builtin function removing an element at an index from an array.
pub(crate) const FN_REMOVE: &str = "remove";

/// Builtin function slicing an array or string.
pub(crate) const FN_SLICE: &str = "slice";

/// Builtin math absolute value.
pub(crate) const FN_ABS: &str = "abs";

/// Builtin math minimum of two numbers.
pub(crate) const FN_MIN: &str = "min";

/// Builtin math maximum of two numbers.
pub(crate) const FN_MAX: &str = "max";

/// Builtin math clamp.
pub(crate) const FN_CLAMP: &str = "clamp";

/// Builtin math floor.
pub(crate) const FN_FLOOR: &str = "floor";

/// Builtin math ceil.
pub(crate) const FN_CEIL: &str = "ceil";

/// Builtin math round.
pub(crate) const FN_ROUND: &str = "round";

/// Builtin math square root.
pub(crate) const FN_SQRT: &str = "sqrt";

/// Builtin math sine.
pub(crate) const FN_SIN: &str = "sin";

/// Builtin math cosine.
pub(crate) const FN_COS: &str = "cos";

/// Builtin deterministic pseudo-random float in `[0.0, 1.0)`.
pub(crate) const FN_RAND: &str = "rand";

/// Builtin deterministic pseudo-random integer in `[lo, hi]`.
pub(crate) const FN_RAND_INT: &str = "rand_int";

/// Builtin string conversion helper.
pub(crate) const FN_STR: &str = "str";

/// Builtin numeric conversion helper.
pub(crate) const FN_NUM: &str = "num";

/// Builtin helper returning object keys as an array of strings.
pub(crate) const FN_KEYS: &str = "keys";

/// Builtin helper setting a live toast message inside the app card.
pub(crate) const FN_TOAST: &str = "toast";

/// Canvas primitive clearing the surface with a solid background color.
pub(crate) const DRAW_CLEAR: &str = "clear";

/// Canvas primitive drawing a filled rectangle or rounded rectangle.
pub(crate) const DRAW_RECT: &str = "rect";

/// Canvas primitive drawing a stroked rectangle or rounded rectangle.
pub(crate) const DRAW_RECT_STROKE: &str = "rect_stroke";

/// Canvas primitive drawing a filled circle.
pub(crate) const DRAW_CIRCLE: &str = "circle";

/// Canvas primitive drawing a stroked circle.
pub(crate) const DRAW_CIRCLE_STROKE: &str = "circle_stroke";

/// Canvas primitive drawing a straight vector line segment.
pub(crate) const DRAW_LINE: &str = "line";

/// Canvas primitive drawing text at `(x, y)`.
pub(crate) const DRAW_TEXT: &str = "text";
