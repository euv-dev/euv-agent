use super::*;

/// Parsed OpenUI-Lang AST expression supporting zero-JSON streaming UI declarations and `@Action(...)` directives.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenUiExpr {
    /// UTF-8 string literal (`"..."` or `'...'`).
    String(String),
    /// Floating-point numeric literal (`42`, `-3.14`).
    Number(f64),
    /// Boolean literal (`true` / `false`).
    Bool(bool),
    /// Null literal (`null`).
    Null,
    /// Hoisted identifier reference (for example `hdr`, `m1`, `actions`).
    Ident(String),
    /// Ordered expression array (`[a, b, c]`).
    Array(Vec<OpenUiExpr>),
    /// Key-value property map (`{gap: 10, tone: "success"}`).
    Object(BTreeMap<String, OpenUiExpr>),
    /// Component call expression (`Stack([a, b], "vertical", 8)`).
    Call {
        /// Component or constructor identifier.
        name: String,
        /// Ordered positional and optional trailing-map arguments.
        args: Vec<OpenUiExpr>,
    },
    /// Interactive client action invocation prefixed with `@` (for example `@ToAssistant("Run tests")`).
    Action {
        /// Action identifier without leading `@`.
        name: String,
        /// Ordered action arguments.
        args: Vec<OpenUiExpr>,
    },
}

/// Lexical token produced by the zero-JSON OpenUI-Lang line tokenizer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum OpenUiToken {
    /// Identifier token (`root`, `Stack`, `primary`).
    Ident(String),
    /// Action prefix identifier (`@ToAssistant`, `@Set`, `@Increment`).
    Action(String),
    /// String literal token.
    String(String),
    /// Numeric literal token.
    Number(f64),
    /// Boolean literal token.
    Bool(bool),
    /// Null literal token.
    Null,
    /// Assignment operator `=`.
    Equals,
    /// Left parenthesis `(`.
    LParen,
    /// Right parenthesis `)`.
    RParen,
    /// Left bracket `[`.
    LBracket,
    /// Right bracket `]`.
    RBracket,
    /// Left brace `{`.
    LBrace,
    /// Right brace `}`.
    RBrace,
    /// Comma `,`.
    Comma,
    /// Colon `:`.
    Colon,
}
