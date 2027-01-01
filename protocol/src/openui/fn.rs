use super::*;

/// Returns `true` when `raw` looks like a line-oriented OpenUI-Lang program (`ident = Component(...)`) rather than JSON.
///
/// # Arguments
///
/// - `&str` - Raw payload text extracted from a fenced block or `render_euv_ui` tool argument.
///
/// # Returns
///
/// - `bool` - `true` when the first meaningful line is an OpenUI-Lang assignment statement.
#[must_use]
pub(crate) fn looks_like_openui_program(raw: &str) -> bool {
    for line in raw.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('{') || trimmed.starts_with('[') {
            return false;
        }
        if let Some((lhs, rhs)) = trimmed.split_once('=') {
            let lhs_trim: &str = lhs.trim();
            let rhs_trim: &str = rhs.trim();
            let valid_ident: bool = !lhs_trim.is_empty()
                && lhs_trim
                    .chars()
                    .enumerate()
                    .all(|(idx, ch): (usize, char)| {
                        if idx == 0 {
                            ch.is_ascii_alphabetic() || ch == '_'
                        } else {
                            ch.is_ascii_alphanumeric() || ch == '_'
                        }
                    });
            return valid_ident && !rhs_trim.is_empty();
        }
        return false;
    }
    false
}

/// Tokenizes one logical OpenUI-Lang statement into lexical tokens.
///
/// # Arguments
///
/// - `&str` - Single OpenUI-Lang statement text.
///
/// # Returns
///
/// - `Result<Vec<OpenUiToken>, String>` - Token stream or syntax diagnostic.
pub(crate) fn tokenize_openui_statement(input: &str) -> Result<Vec<OpenUiToken>, String> {
    let bytes: &[u8] = input.as_bytes();
    let len: usize = bytes.len();
    let mut i: usize = 0;
    let mut out: Vec<OpenUiToken> = Vec::new();
    while i < len {
        let b: u8 = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            break;
        }
        match b {
            b'=' => {
                out.push(OpenUiToken::Equals);
                i += 1;
            }
            b'(' => {
                out.push(OpenUiToken::LParen);
                i += 1;
            }
            b')' => {
                out.push(OpenUiToken::RParen);
                i += 1;
            }
            b'[' => {
                out.push(OpenUiToken::LBracket);
                i += 1;
            }
            b']' => {
                out.push(OpenUiToken::RBracket);
                i += 1;
            }
            b'{' => {
                out.push(OpenUiToken::LBrace);
                i += 1;
            }
            b'}' => {
                out.push(OpenUiToken::RBrace);
                i += 1;
            }
            b',' => {
                out.push(OpenUiToken::Comma);
                i += 1;
            }
            b':' => {
                out.push(OpenUiToken::Colon);
                i += 1;
            }
            b'"' | b'\'' => {
                let quote: u8 = b;
                if bytes[i..].starts_with(OPENUI_TRIPLE_QUOTE_BYTES) {
                    i += 3;
                    let mut s: String = String::new();
                    let mut closed: bool = false;
                    while i < len {
                        if bytes[i..].starts_with(OPENUI_TRIPLE_QUOTE_BYTES) {
                            closed = true;
                            i += 3;
                            break;
                        }
                        let rest: &str = &input[i..];
                        let Some(ch) = rest.chars().next() else {
                            break;
                        };
                        s.push(ch);
                        i += ch.len_utf8();
                    }
                    if !closed {
                        return Err("unterminated OpenUI-Lang triple-quoted string".to_string());
                    }
                    out.push(OpenUiToken::String(s));
                    continue;
                }
                i += 1;
                let mut s: String = String::new();
                let mut closed: bool = false;
                while i < len {
                    let ch_b: u8 = bytes[i];
                    if ch_b == b'\\' && i + 1 < len {
                        i += 1;
                        let esc: u8 = bytes[i];
                        match esc {
                            b'n' => s.push('\n'),
                            b'r' => s.push('\r'),
                            b't' => s.push('\t'),
                            b'\\' => s.push('\\'),
                            b'"' => s.push('"'),
                            b'\'' => s.push('\''),
                            other => s.push(other as char),
                        }
                        i += 1;
                        continue;
                    }
                    if ch_b == quote {
                        closed = true;
                        i += 1;
                        break;
                    }
                    let rest: &str = &input[i..];
                    let Some(ch) = rest.chars().next() else {
                        break;
                    };
                    s.push(ch);
                    i += ch.len_utf8();
                }
                if !closed {
                    return Err("unterminated OpenUI-Lang string literal".to_string());
                }
                out.push(OpenUiToken::String(s));
            }
            b'@' => {
                i += 1;
                let start: usize = i;
                while i < len
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
                {
                    i += 1;
                }
                let action_name: &str = &input[start..i];
                if action_name.is_empty() {
                    return Err("expected action name after `@`".to_string());
                }
                out.push(OpenUiToken::Action(action_name.to_string()));
            }
            b'-' | b'0'..=b'9' => {
                let start: usize = i;
                if b == b'-' {
                    i += 1;
                }
                let mut saw_digit: bool = false;
                while i < len && bytes[i].is_ascii_digit() {
                    saw_digit = true;
                    i += 1;
                }
                if i < len && bytes[i] == b'.' {
                    i += 1;
                    while i < len && bytes[i].is_ascii_digit() {
                        saw_digit = true;
                        i += 1;
                    }
                }
                if !saw_digit {
                    return Err("invalid numeric token in OpenUI-Lang".to_string());
                }
                let num_slice: &str = &input[start..i];
                let val: f64 = num_slice
                    .parse::<f64>()
                    .map_err(|_| format!("invalid number `{num_slice}`"))?;
                out.push(OpenUiToken::Number(val));
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let start: usize = i;
                while i < len
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
                {
                    i += 1;
                }
                let ident: &str = &input[start..i];
                match ident {
                    "true" => out.push(OpenUiToken::Bool(true)),
                    "false" => out.push(OpenUiToken::Bool(false)),
                    "null" => out.push(OpenUiToken::Null),
                    _ => out.push(OpenUiToken::Ident(ident.to_string())),
                }
            }
            other => {
                return Err(format!(
                    "unexpected character `{}` in OpenUI-Lang",
                    other as char
                ));
            }
        }
    }
    Ok(out)
}

/// Splits raw OpenUI-Lang text into balanced logical statements, preserving multiline triple-quoted scripts and auto-closing an incomplete trailing list/call when `streaming` is `true`.
///
/// # Arguments
///
/// - `&str` - Raw OpenUI-Lang source text.
/// - `bool` - When `true`, salvages completed items inside an unclosed trailing statement for progressive streaming rendering.
///
/// # Returns
///
/// - `Vec<String>` - Logical statement buffers.
pub(crate) fn split_openui_logical_statements(raw: &str, streaming: bool) -> Vec<String> {
    let mut statements: Vec<String> = Vec::new();
    let mut cur: String = String::new();
    let mut delim_stack: Vec<char> = Vec::new();
    let mut in_triple_quote: bool = false;
    let mut in_quote: Option<char> = None;
    let mut escaped: bool = false;
    for line in raw.lines() {
        let trimmed: &str = line.trim();
        if !in_triple_quote
            && cur.is_empty()
            && (trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#'))
        {
            continue;
        }
        if !cur.is_empty() {
            if in_triple_quote {
                cur.push('\n');
            } else {
                cur.push(' ');
            }
        }
        let line_slice: &str = if in_triple_quote { line } else { trimmed };
        cur.push_str(line_slice);
        let bytes: &[u8] = line_slice.as_bytes();
        let mut idx: usize = 0;
        while idx < bytes.len() {
            let b: u8 = bytes[idx];
            if in_triple_quote {
                if bytes[idx..].starts_with(OPENUI_TRIPLE_QUOTE_BYTES) {
                    in_triple_quote = false;
                    idx += 3;
                    continue;
                }
                idx += 1;
                continue;
            }
            if let Some(q) = in_quote {
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == q as u8 {
                    in_quote = None;
                }
                idx += 1;
                continue;
            }
            if b == b'/' && idx + 1 < bytes.len() && bytes[idx + 1] == b'/' {
                break;
            }
            if bytes[idx..].starts_with(OPENUI_TRIPLE_QUOTE_BYTES) {
                in_triple_quote = true;
                idx += 3;
                continue;
            }
            match b {
                b'"' | b'\'' => in_quote = Some(b as char),
                b'(' => delim_stack.push(')'),
                b'[' => delim_stack.push(']'),
                b'{' => delim_stack.push('}'),
                b')' | b']' | b'}' => {
                    let _: Option<char> = delim_stack.pop();
                }
                _ => {}
            }
            idx += 1;
        }
        if !in_triple_quote && in_quote.is_none() && delim_stack.is_empty() {
            let stmt: String = cur.trim().to_string();
            if !stmt.is_empty() {
                statements.push(stmt);
            }
            cur.clear();
        }
    }
    if streaming
        && !cur.trim().is_empty()
        && let Some(salvaged) = salvage_streaming_openui_statement(&cur)
    {
        statements.push(salvaged);
    }
    statements
}

/// Salvages all completed elements inside an unclosed streaming OpenUI-Lang statement by trimming any partial tail item at the last balanced comma and synthesizing missing closing delimiters.
///
/// # Arguments
///
/// - `&str` - Unclosed in-flight OpenUI-Lang statement buffer.
///
/// # Returns
///
/// - `Option<String>` - Balanced statement suitable for progressive rendering, or `None` if no complete prefix exists yet.
#[must_use]
pub(crate) fn salvage_streaming_openui_statement(raw: &str) -> Option<String> {
    let bytes: &[u8] = raw.as_bytes();
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut in_triple: bool = false;
    let mut in_quote: Option<u8> = None;
    let mut escaped: bool = false;
    let mut last_safe_comma: Option<(usize, Vec<char>)> = None;
    let mut i: usize = 0;
    while i < bytes.len() {
        let b: u8 = bytes[i];
        if in_triple {
            if bytes[i..].starts_with(OPENUI_TRIPLE_QUOTE_BYTES) {
                in_triple = false;
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(OPENUI_TRIPLE_QUOTE_BYTES) {
            in_triple = true;
            i += 3;
            continue;
        }
        match b {
            b'"' | b'\'' => in_quote = Some(b),
            b'(' => stack.push((')', i)),
            b'[' => stack.push((']', i)),
            b'{' => stack.push(('}', i)),
            b')' | b']' | b'}' => {
                let _: Option<(char, usize)> = stack.pop();
            }
            b',' if !stack.is_empty() => {
                let closers: Vec<char> = stack.iter().map(|(c, _): &(char, usize)| *c).collect();
                last_safe_comma = Some((i, closers));
            }
            _ => {}
        }
        i += 1;
    }
    if let Some((comma_idx, closers)) = last_safe_comma {
        let mut out: String = raw[..comma_idx].trim_end().to_string();
        for closer in closers.into_iter().rev() {
            out.push(closer);
        }
        return Some(out);
    }
    if !in_triple && in_quote.is_none() && !stack.is_empty() {
        let mut out: String = raw.trim_end().to_string();
        while out.ends_with(',') || out.ends_with(':') {
            let _: Option<char> = out.pop();
            out = out.trim_end().to_string();
        }
        for (closer, _) in stack.into_iter().rev() {
            out.push(closer);
        }
        return Some(out);
    }
    None
}

/// Parses one logical OpenUI-Lang statement (`ident = expr`) and merges its binding into `prog`.
///
/// # Arguments
///
/// - `&str` - Single logical OpenUI-Lang statement string.
/// - `bool` - When `true`, suppresses non-fatal streaming parse diagnostics.
/// - `&mut OpenUiProgram` - Target program receiving the parsed binding.
pub(crate) fn ingest_openui_statement(stmt: &str, streaming: bool, prog: &mut OpenUiProgram) {
    let tokens: Vec<OpenUiToken> = match tokenize_openui_statement(stmt) {
        Ok(toks) => toks,
        Err(err) => {
            if !streaming {
                prog.problems.push(err);
            }
            return;
        }
    };
    if tokens.len() < 3 {
        return;
    }
    let OpenUiToken::Ident(lhs_name) = &tokens[0] else {
        return;
    };
    if tokens[1] != OpenUiToken::Equals {
        return;
    }
    let mut cursor: OpenUiTokenCursor<'_> = OpenUiTokenCursor {
        tokens: &tokens[2..],
        pos: 0,
    };
    match cursor.parse_expr() {
        Ok(expr) => {
            let name_owned: String = lhs_name.clone();
            let is_script_decl: bool = matches!(
                &expr,
                OpenUiExpr::Call { name, .. } if name.eq_ignore_ascii_case(OPENUI_KW_SCRIPT)
            );
            let is_ui_call: bool = matches!(&expr, OpenUiExpr::Call { .. }) && !is_script_decl;
            if prog.entry_ident.is_empty()
                && name_owned != OPENUI_STATE_IDENT
                && name_owned != OPENUI_TITLE_IDENT
                && name_owned != OPENUI_APP_ID_IDENT
                && is_ui_call
            {
                prog.entry_ident = name_owned.clone();
            }
            if name_owned == OPENUI_ROOT_IDENT {
                prog.entry_ident = OPENUI_ROOT_IDENT.to_string();
            }
            let _: Option<OpenUiExpr> = prog.bindings.insert(name_owned, expr);
        }
        Err(err) => {
            if !streaming {
                prog.problems.push(format!("{lhs_name}: {err}"));
            }
        }
    }
}

/// Parses an OpenUI-Lang program string into a hoisted [`OpenUiProgram`], tolerating incomplete trailing lines when `streaming` is `true`.
///
/// # Arguments
///
/// - `&str` - Raw OpenUI-Lang source program.
/// - `bool` - When `true`, silently drops incomplete trailing tokens for flicker-free progressive rendering.
///
/// # Returns
///
/// - `OpenUiProgram` - Hoisted bindings, entry identifier, and non-fatal diagnostics.
#[must_use]
pub(crate) fn parse_openui_program(raw: &str, streaming: bool) -> OpenUiProgram {
    let mut prog: OpenUiProgram = OpenUiProgram::default();
    let statements: Vec<String> = split_openui_logical_statements(raw, streaming);
    for stmt in statements {
        ingest_openui_statement(&stmt, streaming, &mut prog);
    }
    prog
}

/// Compiles a pre-parsed [`OpenUiProgram`] into a validated [`DynamicUiBlock::LiveEuvApp`].
///
/// # Arguments
///
/// - `&OpenUiProgram` - Parsed OpenUI-Lang program bindings.
/// - `bool` - Enables progressive mid-stream forward-reference tolerance when `true`.
///
/// # Returns
///
/// - `Result<DynamicUiBlock, String>` - Validated native [`DynamicUiBlock`] or compile error.
pub(crate) fn compile_openui_program_to_block(
    program: &OpenUiProgram,
    streaming: bool,
) -> Result<DynamicUiBlock, String> {
    if program.entry_ident.is_empty() {
        return Err("OpenUI-Lang program has no root statement".to_string());
    }
    let Some(root_expr) = program.bindings.get(&program.entry_ident) else {
        return Err("OpenUI-Lang entry binding missing".to_string());
    };
    let mut ctx: OpenUiCompileCtx<'_> = OpenUiCompileCtx {
        bindings: &program.bindings,
        initial_state: BTreeMap::new(),
        handlers: BTreeMap::new(),
        next_action_id: 0,
        streaming,
    };
    if let Some(OpenUiExpr::Object(state_map)) = program.bindings.get(OPENUI_STATE_IDENT) {
        for (k, v) in state_map.iter() {
            let _: Option<serde_json::Value> =
                ctx.initial_state.insert(k.clone(), ctx.expr_to_json(v, 0));
        }
    }
    ctx.register_named_script_handlers();
    let explicit_app_id: String = ctx
        .bindings
        .get(OPENUI_APP_ID_IDENT)
        .and_then(|expr: &OpenUiExpr| ctx.resolve_string(expr, 0))
        .filter(|s: &String| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_OPENUI_APP_ID.to_string());
    let explicit_title: String = ctx
        .bindings
        .get(OPENUI_TITLE_IDENT)
        .and_then(|expr: &OpenUiExpr| ctx.resolve_string(expr, 0))
        .filter(|s: &String| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_OPENUI_TITLE.to_string());
    let root_node: EuvDynamicNode = ctx
        .compile_node(root_expr, 0)
        .ok_or_else(|| "OpenUI-Lang root expression did not compile to a UI node".to_string())?;
    let block: DynamicUiBlock = DynamicUiBlock::LiveEuvApp {
        app_id: explicit_app_id,
        title: explicit_title,
        initial_state: ctx.initial_state,
        root: Box::new(root_node),
        handlers: ctx.handlers,
    };
    validate_dynamic_ui_block(&block)?;
    Ok(block)
}

/// Maps a semantic tone keyword string into [`DynamicTone`].
///
/// # Arguments
///
/// - `&str` - Raw tone string (`"primary"`, `"success"`, `"warning"`, `"destructive"`, etc.).
///
/// # Returns
///
/// - `DynamicTone` - Normalized tone enum value.
#[must_use]
pub(crate) fn parse_openui_tone(raw: &str) -> DynamicTone {
    match raw.trim().to_ascii_lowercase().as_str() {
        OPENUI_KW_PRIMARY | "info" | "accent" => DynamicTone::Primary,
        "success" | "ok" | "positive" => DynamicTone::Success,
        "warning" | "warn" | "caution" => DynamicTone::Warning,
        "destructive" | "danger" | "error" => DynamicTone::Destructive,
        _ => DynamicTone::Neutral,
    }
}

/// Maps a button emphasis keyword string into [`DynamicButtonVariant`].
///
/// # Arguments
///
/// - `&str` - Raw button variant string (`"primary"`, `"secondary"`, `"outline"`, `"destructive"`, `"ghost"`).
///
/// # Returns
///
/// - `DynamicButtonVariant` - Normalized button variant.
#[must_use]
pub(crate) fn parse_openui_button_variant(raw: &str) -> DynamicButtonVariant {
    match raw.trim().to_ascii_lowercase().as_str() {
        OPENUI_KW_PRIMARY => DynamicButtonVariant::Primary,
        "secondary" => DynamicButtonVariant::Secondary,
        "destructive" | "danger" => DynamicButtonVariant::Destructive,
        "ghost" => DynamicButtonVariant::Ghost,
        _ => DynamicButtonVariant::Outline,
    }
}

/// Maps a chart kind keyword string into [`DynamicChartKind`].
///
/// # Arguments
///
/// - `&str` - Raw chart type string (`"bar"`, `"line"`, `"area"`).
///
/// # Returns
///
/// - `DynamicChartKind` - Normalized chart kind.
#[must_use]
pub(crate) fn parse_openui_chart_kind(raw: &str) -> DynamicChartKind {
    match raw.trim().to_ascii_lowercase().as_str() {
        "line" => DynamicChartKind::Line,
        "area" => DynamicChartKind::Area,
        _ => DynamicChartKind::Bar,
    }
}

/// Compiles an OpenUI-Lang program string directly into a validated [`DynamicUiBlock::LiveEuvApp`].
///
/// # Arguments
///
/// - `&str` - Raw OpenUI-Lang program source.
/// - `bool` - When `true`, enables progressive mid-stream compilation with forward-ref tolerance.
///
/// # Returns
///
/// - `Result<DynamicUiBlock, String>` - Validated native [`DynamicUiBlock`] or parse error.
pub(crate) fn compile_openui_to_block(
    raw: &str,
    streaming: bool,
) -> Result<DynamicUiBlock, String> {
    let program: OpenUiProgram = parse_openui_program(raw, streaming);
    compile_openui_program_to_block(&program, streaming)
}
