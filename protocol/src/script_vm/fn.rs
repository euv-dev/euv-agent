use super::*;

/// Lexes a sandboxed dynamic script source string into a flat token vector.
///
/// # Arguments
///
/// - `&str` - Raw script source code.
///
/// # Returns
///
/// - `Result<Vec<ScriptToken>, String>` - Token sequence or syntax error.
pub(crate) fn lex_script_source(src: &str) -> Result<Vec<ScriptToken>, String> {
    if src.len() > SCRIPT_VM_MAX_SOURCE_BYTES {
        return Err(ERR_SCRIPT_SOURCE_TOO_LARGE.to_string());
    }
    let bytes: &[u8] = src.as_bytes();
    let len: usize = bytes.len();
    let mut i: usize = 0;
    let mut out: Vec<ScriptToken> = Vec::new();
    while i < len {
        let b: u8 = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            i += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            continue;
        }
        if b == b'"' || b == b'\'' {
            let quote: u8 = b;
            i += 1;
            let mut buf: String = String::new();
            let mut closed: bool = false;
            while i < len {
                let ch_b: u8 = bytes[i];
                if ch_b == b'\\' && i + 1 < len {
                    i += 1;
                    let esc: u8 = bytes[i];
                    match esc {
                        b'n' => buf.push('\n'),
                        b'r' => buf.push('\r'),
                        b't' => buf.push('\t'),
                        b'\\' => buf.push('\\'),
                        b'"' => buf.push('"'),
                        b'\'' => buf.push('\''),
                        other => buf.push(other as char),
                    }
                    i += 1;
                    continue;
                }
                if ch_b == quote {
                    closed = true;
                    i += 1;
                    break;
                }
                let rest: &str = &src[i..];
                let Some(ch) = rest.chars().next() else {
                    break;
                };
                buf.push(ch);
                i += ch.len_utf8();
            }
            if !closed {
                return Err(ERR_SCRIPT_UNTERMINATED_STR.to_string());
            }
            out.push(ScriptToken::String(buf));
            continue;
        }
        if b.is_ascii_digit() {
            let start: usize = i;
            while i < len && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < len && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let slice: &str = &src[start..i];
            let num: f64 = slice
                .parse::<f64>()
                .map_err(|_| format!("invalid script number `{slice}`"))?;
            out.push(ScriptToken::Number(num));
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let start: usize = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word: &str = &src[start..i];
            match word {
                KW_TRUE => out.push(ScriptToken::Bool(true)),
                KW_FALSE => out.push(ScriptToken::Bool(false)),
                KW_NULL => out.push(ScriptToken::Null),
                _ => out.push(ScriptToken::Ident(word.to_string())),
            }
            continue;
        }
        let next_b: u8 = if i + 1 < len { bytes[i + 1] } else { 0 };
        match (b, next_b) {
            (b'=', b'=') => {
                out.push(ScriptToken::Eq);
                i += 2;
            }
            (b'!', b'=') => {
                out.push(ScriptToken::Ne);
                i += 2;
            }
            (b'<', b'=') => {
                out.push(ScriptToken::Le);
                i += 2;
            }
            (b'>', b'=') => {
                out.push(ScriptToken::Ge);
                i += 2;
            }
            (b'&', b'&') => {
                out.push(ScriptToken::And);
                i += 2;
            }
            (b'|', b'|') => {
                out.push(ScriptToken::Or);
                i += 2;
            }
            (b'.', b'.') => {
                out.push(ScriptToken::DotDot);
                i += 2;
            }
            (b'+', b'=') => {
                out.push(ScriptToken::PlusAssign);
                i += 2;
            }
            (b'-', b'=') => {
                out.push(ScriptToken::MinusAssign);
                i += 2;
            }
            (b'*', b'=') => {
                out.push(ScriptToken::StarAssign);
                i += 2;
            }
            (b'/', b'=') => {
                out.push(ScriptToken::SlashAssign);
                i += 2;
            }
            (b'(', _) => {
                out.push(ScriptToken::LParen);
                i += 1;
            }
            (b')', _) => {
                out.push(ScriptToken::RParen);
                i += 1;
            }
            (b'[', _) => {
                out.push(ScriptToken::LBracket);
                i += 1;
            }
            (b']', _) => {
                out.push(ScriptToken::RBracket);
                i += 1;
            }
            (b'{', _) => {
                out.push(ScriptToken::LBrace);
                i += 1;
            }
            (b'}', _) => {
                out.push(ScriptToken::RBrace);
                i += 1;
            }
            (b',', _) => {
                out.push(ScriptToken::Comma);
                i += 1;
            }
            (b':', _) => {
                out.push(ScriptToken::Colon);
                i += 1;
            }
            (b';', _) => {
                out.push(ScriptToken::Semi);
                i += 1;
            }
            (b'.', _) => {
                out.push(ScriptToken::Dot);
                i += 1;
            }
            (b'=', _) => {
                out.push(ScriptToken::Assign);
                i += 1;
            }
            (b'+', _) => {
                out.push(ScriptToken::Plus);
                i += 1;
            }
            (b'-', _) => {
                out.push(ScriptToken::Minus);
                i += 1;
            }
            (b'*', _) => {
                out.push(ScriptToken::Star);
                i += 1;
            }
            (b'/', _) => {
                out.push(ScriptToken::Slash);
                i += 1;
            }
            (b'%', _) => {
                out.push(ScriptToken::Percent);
                i += 1;
            }
            (b'<', _) => {
                out.push(ScriptToken::Lt);
                i += 1;
            }
            (b'>', _) => {
                out.push(ScriptToken::Gt);
                i += 1;
            }
            (b'!', _) => {
                out.push(ScriptToken::Not);
                i += 1;
            }
            (other, _) => {
                return Err(format!("unexpected script character `{}`", other as char));
            }
        }
    }
    Ok(out)
}

/// Evaluates JavaScript-like truthiness for a JSON-compatible runtime value.
///
/// # Arguments
///
/// - `&serde_json::Value` - Runtime value to test.
///
/// # Returns
///
/// - `bool` - `true` when value is truthy.
#[must_use]
pub(crate) fn script_val_is_truthy(val: &serde_json::Value) -> bool {
    match val {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().is_some_and(|f: f64| f != 0.0 && !f.is_nan()),
        serde_json::Value::String(s) => !s.is_empty(),
        serde_json::Value::Array(arr) => !arr.is_empty(),
        serde_json::Value::Object(map) => !map.is_empty(),
    }
}

/// Converts a runtime value to finite `f64`, falling back to `0.0`.
///
/// # Arguments
///
/// - `&serde_json::Value` - Runtime value to coerce.
///
/// # Returns
///
/// - `f64` - Finite floating-point numeric representation.
#[must_use]
pub(crate) fn script_val_as_f64(val: &serde_json::Value) -> f64 {
    let raw: f64 = match val {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
        serde_json::Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        serde_json::Value::String(s) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    };
    if raw.is_finite() { raw } else { 0.0 }
}

/// Wraps a finite `f64` into a compact `serde_json::Value` (preserving exact integer representation when whole).
///
/// # Arguments
///
/// - `f64` - Floating-point number to box.
///
/// # Returns
///
/// - `serde_json::Value` - JSON numeric value or `0` when non-finite.
#[must_use]
pub(crate) fn script_num_to_val(num: f64) -> serde_json::Value {
    if !num.is_finite() {
        return serde_json::Value::from(0);
    }
    if num.fract() == 0.0 && num >= (i64::MIN as f64) && num <= (i64::MAX as f64) {
        return serde_json::Value::from(num as i64);
    }
    serde_json::Number::from_f64(num)
        .map(serde_json::Value::Number)
        .unwrap_or_else(|| serde_json::Value::from(0))
}

/// Converts a runtime value to display text without extra JSON quotes around strings.
///
/// # Arguments
///
/// - `&serde_json::Value` - Runtime value to format.
///
/// # Returns
///
/// - `String` - Human-readable string representation.
#[must_use]
pub(crate) fn script_val_to_string(val: &serde_json::Value) -> String {
    match val {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Converts a `BTreeMap<String, serde_json::Value>` into a `serde_json::Value::Object`.
///
/// # Arguments
///
/// - `&BTreeMap<String, serde_json::Value>` - Source map.
///
/// # Returns
///
/// - `serde_json::Value` - Object JSON value.
#[must_use]
pub(crate) fn script_btree_to_obj(map: &BTreeMap<String, serde_json::Value>) -> serde_json::Value {
    let mut obj: Map<String, serde_json::Value> = Map::with_capacity(map.len());
    for (k, v) in map.iter() {
        let _: Option<serde_json::Value> = obj.insert(k.clone(), v.clone());
    }
    serde_json::Value::Object(obj)
}

/// Applies an assignment operator (`=`, `+=`, `-=`, `*=`, `/=`) to `cur` and `rhs`.
///
/// # Arguments
///
/// - `ScriptAssignOp` - Assignment operator kind.
/// - `&serde_json::Value` - Existing target value.
/// - `serde_json::Value` - Evaluated right-hand operand.
///
/// # Returns
///
/// - `Result<serde_json::Value, String>` - Computed replacement value or error.
pub(crate) fn apply_script_assign_op(
    op: ScriptAssignOp,
    cur: &serde_json::Value,
    rhs: serde_json::Value,
) -> Result<serde_json::Value, String> {
    match op {
        ScriptAssignOp::Set => Ok(rhs),
        ScriptAssignOp::Add => {
            if cur.is_string() || rhs.is_string() {
                let mut combined: String = script_val_to_string(cur);
                combined.push_str(&script_val_to_string(&rhs));
                Ok(serde_json::Value::String(combined))
            } else {
                Ok(script_num_to_val(
                    script_val_as_f64(cur) + script_val_as_f64(&rhs),
                ))
            }
        }
        ScriptAssignOp::Sub => Ok(script_num_to_val(
            script_val_as_f64(cur) - script_val_as_f64(&rhs),
        )),
        ScriptAssignOp::Mul => Ok(script_num_to_val(
            script_val_as_f64(cur) * script_val_as_f64(&rhs),
        )),
        ScriptAssignOp::Div => {
            let denom: f64 = script_val_as_f64(&rhs);
            if denom == 0.0 {
                return Err(ERR_SCRIPT_DIV_ZERO.to_string());
            }
            Ok(script_num_to_val(script_val_as_f64(cur) / denom))
        }
    }
}

/// Mutates a nested JSON value along `segs` (object keys and array indices) using `op` and `rhs`.
///
/// # Arguments
///
/// - `&mut serde_json::Value` - Root value to mutate.
/// - `&[serde_json::Value]` - Evaluated path keys (string for field, number for index).
/// - `ScriptAssignOp` - Assignment operator kind.
/// - `serde_json::Value` - Evaluated right-hand operand.
///
/// # Returns
///
/// - `Result<(), String>` - Unit on success or sandbox bounds diagnostic.
pub(crate) fn mutate_script_nested_value(
    target: &mut serde_json::Value,
    segs: &[serde_json::Value],
    op: ScriptAssignOp,
    rhs: serde_json::Value,
) -> Result<(), String> {
    let Some((first, rest)) = segs.split_first() else {
        let next: serde_json::Value = apply_script_assign_op(op, target, rhs)?;
        *target = next;
        return Ok(());
    };
    match first {
        serde_json::Value::String(field) => {
            if !target.is_object() {
                *target = serde_json::Value::Object(Map::new());
            }
            let Some(map) = target.as_object_mut() else {
                return Ok(());
            };
            if !map.contains_key(field) && map.len() >= SCRIPT_VM_MAX_COLLECTION_LEN {
                return Err(ERR_SCRIPT_COLLECTION_LIMIT.to_string());
            }
            let entry: &mut serde_json::Value =
                map.entry(field.clone()).or_insert(serde_json::Value::Null);
            mutate_script_nested_value(entry, rest, op, rhs)
        }
        _ => {
            let raw_idx: i64 = script_val_as_f64(first) as i64;
            if raw_idx < 0 || (raw_idx as usize) >= SCRIPT_VM_MAX_COLLECTION_LEN {
                return Err(ERR_SCRIPT_COLLECTION_LIMIT.to_string());
            }
            let idx: usize = raw_idx as usize;
            if !target.is_array() {
                *target = serde_json::Value::Array(Vec::new());
            }
            let Some(arr) = target.as_array_mut() else {
                return Ok(());
            };
            if idx >= arr.len() {
                arr.resize(idx + 1, serde_json::Value::Null);
            }
            mutate_script_nested_value(&mut arr[idx], rest, op, rhs)
        }
    }
}

/// Evaluates a binary comparison or arithmetic operator on two evaluated values.
///
/// # Arguments
///
/// - `ScriptBinOp` - Binary operator kind.
/// - `serde_json::Value` - Left operand value.
/// - `serde_json::Value` - Right operand value.
///
/// # Returns
///
/// - `Result<serde_json::Value, String>` - Computed value or arithmetic error.
pub(crate) fn eval_script_binary_op(
    op: ScriptBinOp,
    lhs: serde_json::Value,
    rhs: serde_json::Value,
) -> Result<serde_json::Value, String> {
    match op {
        ScriptBinOp::Add => {
            if lhs.is_string() || rhs.is_string() {
                let mut combined: String = script_val_to_string(&lhs);
                combined.push_str(&script_val_to_string(&rhs));
                Ok(serde_json::Value::String(combined))
            } else {
                Ok(script_num_to_val(
                    script_val_as_f64(&lhs) + script_val_as_f64(&rhs),
                ))
            }
        }
        ScriptBinOp::Sub => Ok(script_num_to_val(
            script_val_as_f64(&lhs) - script_val_as_f64(&rhs),
        )),
        ScriptBinOp::Mul => Ok(script_num_to_val(
            script_val_as_f64(&lhs) * script_val_as_f64(&rhs),
        )),
        ScriptBinOp::Div => {
            let denom: f64 = script_val_as_f64(&rhs);
            if denom == 0.0 {
                return Err(ERR_SCRIPT_DIV_ZERO.to_string());
            }
            Ok(script_num_to_val(script_val_as_f64(&lhs) / denom))
        }
        ScriptBinOp::Rem => {
            let denom: f64 = script_val_as_f64(&rhs);
            if denom == 0.0 {
                return Err(ERR_SCRIPT_DIV_ZERO.to_string());
            }
            Ok(script_num_to_val(script_val_as_f64(&lhs) % denom))
        }
        ScriptBinOp::Eq => {
            let equal: bool = if lhs.is_number() && rhs.is_number() {
                (script_val_as_f64(&lhs) - script_val_as_f64(&rhs)).abs() <= f64::EPSILON
            } else {
                lhs == rhs
            };
            Ok(serde_json::Value::Bool(equal))
        }
        ScriptBinOp::Ne => {
            let equal: bool = if lhs.is_number() && rhs.is_number() {
                (script_val_as_f64(&lhs) - script_val_as_f64(&rhs)).abs() <= f64::EPSILON
            } else {
                lhs == rhs
            };
            Ok(serde_json::Value::Bool(!equal))
        }
        ScriptBinOp::Lt => Ok(serde_json::Value::Bool(
            script_val_as_f64(&lhs) < script_val_as_f64(&rhs),
        )),
        ScriptBinOp::Le => Ok(serde_json::Value::Bool(
            script_val_as_f64(&lhs) <= script_val_as_f64(&rhs),
        )),
        ScriptBinOp::Gt => Ok(serde_json::Value::Bool(
            script_val_as_f64(&lhs) > script_val_as_f64(&rhs),
        )),
        ScriptBinOp::Ge => Ok(serde_json::Value::Bool(
            script_val_as_f64(&lhs) >= script_val_as_f64(&rhs),
        )),
        ScriptBinOp::And => Ok(serde_json::Value::Bool(
            script_val_is_truthy(&lhs) && script_val_is_truthy(&rhs),
        )),
        ScriptBinOp::Or => Ok(serde_json::Value::Bool(
            script_val_is_truthy(&lhs) || script_val_is_truthy(&rhs),
        )),
    }
}
