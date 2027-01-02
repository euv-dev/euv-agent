use super::*;

/// Lexical token emitted by the sandboxed dynamic script lexer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ScriptToken {
    /// Identifier or keyword.
    Ident(String),
    /// Numeric literal.
    Number(f64),
    /// UTF-8 string literal.
    String(String),
    /// Boolean literal.
    Bool(bool),
    /// Null literal.
    Null,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `,`
    Comma,
    /// `:`
    Colon,
    /// `;`
    Semi,
    /// `.`
    Dot,
    /// `..`
    DotDot,
    /// `=`
    Assign,
    /// `+=`
    PlusAssign,
    /// `-=`
    MinusAssign,
    /// `*=`
    StarAssign,
    /// `/=`
    SlashAssign,
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `&&`
    And,
    /// `||`
    Or,
    /// `!`
    Not,
}

/// Binary operator inside a sandboxed script expression.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ScriptBinOp {
    /// Addition or string concatenation.
    Add,
    /// Subtraction.
    Sub,
    /// Multiplication.
    Mul,
    /// Floating-point division.
    Div,
    /// Floating-point remainder.
    Rem,
    /// Structural equality.
    Eq,
    /// Structural inequality.
    Ne,
    /// Numeric less-than.
    Lt,
    /// Numeric less-or-equal.
    Le,
    /// Numeric greater-than.
    Gt,
    /// Numeric greater-or-equal.
    Ge,
    /// Short-circuit logical AND.
    And,
    /// Short-circuit logical OR.
    Or,
}

/// Unary operator inside a sandboxed script expression.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ScriptUnaryOp {
    /// Arithmetic negation (`-x`).
    Neg,
    /// Logical negation (`!x`).
    Not,
}

/// Assignment operator inside a sandboxed script statement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ScriptAssignOp {
    /// Plain assignment (`=`).
    Set,
    /// Add-assign (`+=`).
    Add,
    /// Sub-assign (`-=`).
    Sub,
    /// Mul-assign (`*=`).
    Mul,
    /// Div-assign (`/=`).
    Div,
}

/// Path segment indexing into a variable, state map, object property, or array element.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ScriptPathSeg {
    /// Named property access (`.field`).
    Field(String),
    /// Computed index expression (`[expr]`).
    Index(ScriptExpr),
}

/// Parsed expression node in the sandboxed script AST.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ScriptExpr {
    /// Literal JSON-compatible scalar value.
    Literal(serde_json::Value),
    /// Variable identifier read (unshadowed state/event/width/height fallback).
    Ident(String),
    /// Statically resolved O(1) lexical local variable slot read.
    Slot(u16),
    /// Array literal `[e1, e2, ...]`.
    Array(Vec<ScriptExpr>),
    /// Object literal `{ k: v, ... }`.
    Object(Vec<(String, ScriptExpr)>),
    /// Field access `base.field`.
    Field {
        /// Target expression.
        target: Box<ScriptExpr>,
        /// Property key name.
        field: String,
    },
    /// Indexed access `base[index]`.
    Index {
        /// Target array or object expression.
        target: Box<ScriptExpr>,
        /// Index expression.
        index: Box<ScriptExpr>,
    },
    /// Unary prefix operation.
    Unary {
        /// Operator kind.
        op: ScriptUnaryOp,
        /// Operand expression.
        expr: Box<ScriptExpr>,
    },
    /// Binary infix operation.
    Binary {
        /// Operator kind.
        op: ScriptBinOp,
        /// Left operand.
        left: Box<ScriptExpr>,
        /// Right operand.
        right: Box<ScriptExpr>,
    },
    /// Builtin or draw-primitive function invocation `name(args...)`.
    Call {
        /// Builtin function name.
        name: String,
        /// Evaluated argument expressions.
        args: Vec<ScriptExpr>,
    },
}

/// Parsed statement node in the sandboxed script AST.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ScriptStmt {
    /// Local variable declaration `let name = expr;`.
    Let {
        /// Local variable name.
        name: String,
        /// Statically resolved local slot index.
        slot: u16,
        /// Initializer expression.
        value: ScriptExpr,
    },
    /// Assignment into a local variable or nested `state` path.
    Assign {
        /// Root variable name (`state` or a local binding).
        root: String,
        /// Statically resolved local slot index (`None` for `state.*` writes).
        slot: Option<u16>,
        /// Optional nested field/index path segments.
        path: Vec<ScriptPathSeg>,
        /// Assignment operator.
        op: ScriptAssignOp,
        /// Right-hand value expression.
        value: ScriptExpr,
    },
    /// Standalone expression statement (such as `rect(...)` or `push(...)`).
    Expr(ScriptExpr),
    /// Conditional statement `if (cond) { then } else { else_body }`.
    If {
        /// Branch condition expression.
        cond: ScriptExpr,
        /// Statements executed when truthy.
        then_body: Vec<ScriptStmt>,
        /// Statements executed when falsy.
        else_body: Vec<ScriptStmt>,
    },
    /// Bounded `while (cond) { body }` loop.
    While {
        /// Loop continuation condition.
        cond: ScriptExpr,
        /// Loop body statements.
        body: Vec<ScriptStmt>,
    },
    /// Bounded numeric range loop `for var in start..end { body }`.
    ForRange {
        /// Loop variable name.
        var: String,
        /// Statically resolved loop variable slot index.
        slot: u16,
        /// Inclusive start expression.
        start: ScriptExpr,
        /// Exclusive end expression.
        end: ScriptExpr,
        /// Loop body statements.
        body: Vec<ScriptStmt>,
    },
    /// Bounded collection iteration loop `for var in iterable { body }`.
    ForIn {
        /// Loop variable name.
        var: String,
        /// Statically resolved loop variable slot index.
        slot: u16,
        /// Array expression to iterate.
        iterable: ScriptExpr,
        /// Loop body statements.
        body: Vec<ScriptStmt>,
    },
    /// Exits the innermost active loop.
    Break,
    /// Skips to the next iteration of the innermost active loop.
    Continue,
    /// Returns early from the script with an optional value.
    Return(Option<ScriptExpr>),
}

/// Control-flow signal propagated while interpreting a block of statements.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ScriptFlow {
    /// Normal sequential completion.
    Next,
    /// Active `break` unwinding to the nearest loop.
    Break,
    /// Active `continue` unwinding to the nearest loop.
    Continue,
    /// Active `return` unwinding to the script entrypoint.
    Return(serde_json::Value),
}
