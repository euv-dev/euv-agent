use super::*;

/// Component-kind inspection helpers for [`DynamicUiBlock`].
impl DynamicUiBlock {
    /// Returns the canonical snake-case component kind string for this [`DynamicUiBlock`].
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dynamic UI block reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical component tag name (for example `"webview_surface"` or `"live_euv_app"`).
    #[must_use]
    pub fn component_kind(&self) -> &'static str {
        match self {
            Self::MetricGrid { .. } => COMP_KIND_METRIC_GRID,
            Self::Callout { .. } => COMP_KIND_CALLOUT,
            Self::DataTable { .. } => COMP_KIND_DATA_TABLE,
            Self::Chart { .. } => COMP_KIND_CHART,
            Self::Diagram { .. } => COMP_KIND_DIAGRAM,
            Self::CodePreview { .. } => COMP_KIND_CODE_PREVIEW,
            Self::DiffPreview { .. } => COMP_KIND_DIFF_PREVIEW,
            Self::JsonInspector { .. } => COMP_KIND_JSON_INSPECTOR,
            Self::Questionnaire { .. } => COMP_KIND_QUESTIONNAIRE,
            Self::ActionPanel { .. } => COMP_KIND_ACTION_PANEL,
            Self::WorkflowSteps { .. } => COMP_KIND_WORKFLOW_STEPS,
            Self::ExecutionTrace { .. } => COMP_KIND_EXECUTION_TRACE,
            Self::ProgressCard { .. } => COMP_KIND_PROGRESS_CARD,
            Self::KeyValues { .. } => COMP_KIND_KEY_VALUES,
            Self::ApprovalGate { .. } => COMP_KIND_APPROVAL_GATE,
            Self::SwarmSummary { .. } => COMP_KIND_SWARM_SUMMARY,
            Self::WebViewSurface { .. } => COMP_KIND_WEBVIEW_SURFACE,
            Self::LiveEuvApp { .. } => COMP_KIND_LIVE_EUV_APP,
        }
    }
}

/// Recursive-descent expression evaluation methods for [`DynamicExprParser`].
impl<'a> DynamicExprParser<'a> {
    /// Parses and evaluates the top-level expression including ternary `cond ? a : b`.
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or syntax/runtime error.
    pub(crate) fn parse_ternary(&mut self) -> Result<serde_json::Value, String> {
        self.enter_depth()?;
        let cond: serde_json::Value = self.parse_or()?;
        let out: serde_json::Value = if matches!(self.peek(), Some(DynamicExprToken::Question)) {
            *self.get_mut_pos() += 1;
            let then_val: serde_json::Value = self.parse_ternary()?;
            if !matches!(self.peek(), Some(DynamicExprToken::Colon)) {
                self.leave_depth();
                return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
            }
            *self.get_mut_pos() += 1;
            let else_val: serde_json::Value = self.parse_ternary()?;
            if value_is_truthy(&cond) {
                then_val
            } else {
                else_val
            }
        } else {
            cond
        };
        self.leave_depth();
        Ok(out)
    }

    /// Parses logical OR expressions (`||`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or syntax/runtime error.
    pub(crate) fn parse_or(&mut self) -> Result<serde_json::Value, String> {
        let mut left: serde_json::Value = self.parse_and()?;
        while matches!(self.peek(), Some(DynamicExprToken::OrOr)) {
            *self.get_mut_pos() += 1;
            let right: serde_json::Value = self.parse_and()?;
            left = serde_json::Value::Bool(value_is_truthy(&left) || value_is_truthy(&right));
        }
        Ok(left)
    }

    /// Parses logical AND expressions (`&&`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_and(&mut self) -> Result<serde_json::Value, String> {
        let mut left: serde_json::Value = self.parse_equality()?;
        while matches!(self.peek(), Some(DynamicExprToken::AndAnd)) {
            *self.get_mut_pos() += 1;
            let right: serde_json::Value = self.parse_equality()?;
            left = serde_json::Value::Bool(value_is_truthy(&left) && value_is_truthy(&right));
        }
        Ok(left)
    }

    /// Parses equality comparisons (`==`, `!=`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_equality(&mut self) -> Result<serde_json::Value, String> {
        let mut left: serde_json::Value = self.parse_comparison()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                DynamicExprToken::EqEq => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_comparison()?;
                    left = serde_json::Value::Bool(dynamic_values_equal(&left, &right));
                }
                DynamicExprToken::BangEq => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_comparison()?;
                    left = serde_json::Value::Bool(!dynamic_values_equal(&left, &right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// Parses ordered relational comparisons (`<`, `<=`, `>`, `>=`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_comparison(&mut self) -> Result<serde_json::Value, String> {
        let mut left: serde_json::Value = self.parse_additive()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                DynamicExprToken::Lt => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_additive()?;
                    left = serde_json::Value::Bool(dynamic_value_cmp(&left, &right) < 0);
                }
                DynamicExprToken::LtEq => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_additive()?;
                    left = serde_json::Value::Bool(dynamic_value_cmp(&left, &right) <= 0);
                }
                DynamicExprToken::Gt => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_additive()?;
                    left = serde_json::Value::Bool(dynamic_value_cmp(&left, &right) > 0);
                }
                DynamicExprToken::GtEq => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_additive()?;
                    left = serde_json::Value::Bool(dynamic_value_cmp(&left, &right) >= 0);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// Parses addition, string concatenation, and subtraction (`+`, `-`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_additive(&mut self) -> Result<serde_json::Value, String> {
        let mut left: serde_json::Value = self.parse_multiplicative()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                DynamicExprToken::Plus => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_multiplicative()?;
                    if left.is_string() || right.is_string() {
                        let combined: String = format!(
                            "{}{}",
                            format_dynamic_value(&left),
                            format_dynamic_value(&right)
                        );
                        left = serde_json::Value::String(combined);
                    } else {
                        let sum: f64 = dynamic_value_to_f64(&left) + dynamic_value_to_f64(&right);
                        left = dynamic_f64_to_json(sum);
                    }
                }
                DynamicExprToken::Minus => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_multiplicative()?;
                    let diff: f64 = dynamic_value_to_f64(&left) - dynamic_value_to_f64(&right);
                    left = dynamic_f64_to_json(diff);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// Parses multiplication, division, and modulo (`*`, `/`, `%`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_multiplicative(&mut self) -> Result<serde_json::Value, String> {
        let mut left: serde_json::Value = self.parse_unary()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                DynamicExprToken::Star => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_unary()?;
                    let prod: f64 = dynamic_value_to_f64(&left) * dynamic_value_to_f64(&right);
                    left = dynamic_f64_to_json(prod);
                }
                DynamicExprToken::Slash => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_unary()?;
                    let denom: f64 = dynamic_value_to_f64(&right);
                    if denom.abs() <= f64::EPSILON {
                        return Err(ERR_DYNAMIC_EXPR_DIV_ZERO.to_string());
                    }
                    let quot: f64 = dynamic_value_to_f64(&left) / denom;
                    left = dynamic_f64_to_json(quot);
                }
                DynamicExprToken::Percent => {
                    *self.get_mut_pos() += 1;
                    let right: serde_json::Value = self.parse_unary()?;
                    let denom: f64 = dynamic_value_to_f64(&right);
                    if denom.abs() <= f64::EPSILON {
                        return Err(ERR_DYNAMIC_EXPR_DIV_ZERO.to_string());
                    }
                    let rem: f64 = dynamic_value_to_f64(&left) % denom;
                    left = dynamic_f64_to_json(rem);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// Parses unary negation (`-`) and logical NOT (`!`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_unary(&mut self) -> Result<serde_json::Value, String> {
        if let Some(tok) = self.peek().cloned() {
            match tok {
                DynamicExprToken::Bang => {
                    *self.get_mut_pos() += 1;
                    let inner: serde_json::Value = self.parse_unary()?;
                    return Ok(serde_json::Value::Bool(!value_is_truthy(&inner)));
                }
                DynamicExprToken::Minus => {
                    *self.get_mut_pos() += 1;
                    let inner: serde_json::Value = self.parse_unary()?;
                    return Ok(dynamic_f64_to_json(-dynamic_value_to_f64(&inner)));
                }
                DynamicExprToken::Plus => {
                    *self.get_mut_pos() += 1;
                    let inner: serde_json::Value = self.parse_unary()?;
                    return Ok(dynamic_f64_to_json(dynamic_value_to_f64(&inner)));
                }
                _ => {}
            }
        }
        self.parse_postfix()
    }

    /// Parses postfix bracket indexing (`expr[idx]`) and dotted property access (`expr.field`).
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_postfix(&mut self) -> Result<serde_json::Value, String> {
        let mut value: serde_json::Value = self.parse_primary()?;
        loop {
            if matches!(self.peek(), Some(DynamicExprToken::LBracket)) {
                *self.get_mut_pos() += 1;
                let key_val: serde_json::Value = self.parse_ternary()?;
                if !matches!(self.peek(), Some(DynamicExprToken::RBracket)) {
                    return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
                }
                *self.get_mut_pos() += 1;
                value = index_dynamic_value(&value, &key_val);
            } else if matches!(self.peek(), Some(DynamicExprToken::Dot)) {
                *self.get_mut_pos() += 1;
                let Some(DynamicExprToken::Ident(field_path)) = self.peek().cloned() else {
                    return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
                };
                *self.get_mut_pos() += 1;
                for seg in field_path.split('.') {
                    if seg.is_empty() {
                        continue;
                    }
                    value =
                        index_dynamic_value(&value, &serde_json::Value::String(seg.to_string()));
                }
            } else {
                break;
            }
        }
        Ok(value)
    }

    /// Parses literals, array literals, parenthesized groups, state identifiers, and sandboxed built-in function calls.
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated JSON value or error.
    fn parse_primary(&mut self) -> Result<serde_json::Value, String> {
        let Some(tok) = self.peek().cloned() else {
            return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
        };
        match tok {
            DynamicExprToken::Number(num) => {
                *self.get_mut_pos() += 1;
                Ok(dynamic_f64_to_json(num))
            }
            DynamicExprToken::String(raw) => {
                *self.get_mut_pos() += 1;
                let expanded: String = interpolate_dynamic_template(&raw, self.get_state());
                Ok(serde_json::Value::String(expanded))
            }
            DynamicExprToken::Bool(flag) => {
                *self.get_mut_pos() += 1;
                Ok(serde_json::Value::Bool(flag))
            }
            DynamicExprToken::Null => {
                *self.get_mut_pos() += 1;
                Ok(serde_json::Value::Null)
            }
            DynamicExprToken::LParen => {
                *self.get_mut_pos() += 1;
                let inner: serde_json::Value = self.parse_ternary()?;
                if !matches!(self.peek(), Some(DynamicExprToken::RParen)) {
                    return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
                }
                *self.get_mut_pos() += 1;
                Ok(inner)
            }
            DynamicExprToken::LBracket => {
                *self.get_mut_pos() += 1;
                let mut items: Vec<serde_json::Value> = Vec::new();
                if !matches!(self.peek(), Some(DynamicExprToken::RBracket)) {
                    loop {
                        let elem: serde_json::Value = self.parse_ternary()?;
                        items.push(elem);
                        if matches!(self.peek(), Some(DynamicExprToken::Comma)) {
                            *self.get_mut_pos() += 1;
                        } else {
                            break;
                        }
                    }
                }
                if !matches!(self.peek(), Some(DynamicExprToken::RBracket)) {
                    return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
                }
                *self.get_mut_pos() += 1;
                Ok(serde_json::Value::Array(items))
            }
            DynamicExprToken::Ident(name) => {
                *self.get_mut_pos() += 1;
                if matches!(self.peek(), Some(DynamicExprToken::LParen)) {
                    *self.get_mut_pos() += 1;
                    let mut args: Vec<serde_json::Value> = Vec::new();
                    if !matches!(self.peek(), Some(DynamicExprToken::RParen)) {
                        loop {
                            let arg_val: serde_json::Value = self.parse_ternary()?;
                            args.push(arg_val);
                            if matches!(self.peek(), Some(DynamicExprToken::Comma)) {
                                *self.get_mut_pos() += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.peek(), Some(DynamicExprToken::RParen)) {
                        return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
                    }
                    *self.get_mut_pos() += 1;
                    return eval_dynamic_builtin_fn(&name, &args);
                }
                Ok(lookup_dynamic_state_path(&name, self.get_state())
                    .cloned()
                    .unwrap_or(serde_json::Value::Null))
            }
            _ => Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string()),
        }
    }

    /// Peeks the current token without advancing the cursor.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `Option<&DynamicExprToken>` - Current token when available.
    pub(crate) fn peek(&self) -> Option<&DynamicExprToken> {
        self.get_tokens().get(self.get_pos())
    }

    /// Returns `true` when all tokens have been consumed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` at end-of-stream.
    pub(crate) fn is_eof(&self) -> bool {
        self.get_pos() >= self.get_tokens().len()
    }

    /// Increments parser depth and enforces [`MAX_DYNAMIC_EXPR_DEPTH`].
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when within depth budget.
    fn enter_depth(&mut self) -> Result<(), String> {
        *self.get_mut_depth() += 1;
        if self.get_depth() > MAX_DYNAMIC_EXPR_DEPTH {
            return Err(ERR_DYNAMIC_EXPR_DEPTH.to_string());
        }
        Ok(())
    }

    /// Decrements active parser recursion depth.
    fn leave_depth(&mut self) {
        let depth: usize = self.get_depth().saturating_sub(1);
        *self.get_mut_depth() = depth;
    }
}
