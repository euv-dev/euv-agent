use super::*;

/// Public static associated APIs for [`OpenUiLangParser`].
impl OpenUiLangParser {
    /// Returns `true` when `raw` looks like a zero-JSON OpenUI-Lang program (`ident = Component(...)`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw source payload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when OpenUI-Lang syntax is detected.
    #[must_use]
    pub fn looks_like_openui(raw: &str) -> bool {
        looks_like_openui_program(raw)
    }

    /// Parses an OpenUI-Lang program string into a hoisted [`OpenUiProgram`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw OpenUI-Lang source text.
    /// - `bool` - Enables progressive streaming tolerance when `true`.
    ///
    /// # Returns
    ///
    /// - `OpenUiProgram` - Hoisted AST bindings and non-fatal diagnostics.
    #[must_use]
    pub fn parse_program(raw: &str, streaming: bool) -> OpenUiProgram {
        parse_openui_program(raw, streaming)
    }

    /// Compiles a zero-JSON OpenUI-Lang program into a validated native [`DynamicUiBlock`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw OpenUI-Lang source text.
    /// - `bool` - Enables progressive streaming tolerance when `true`.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicUiBlock, String>` - Validated native dynamic UI block or compile diagnostic.
    pub fn compile_to_block(raw: &str, streaming: bool) -> Result<DynamicUiBlock, String> {
        compile_openui_to_block(raw, streaming)
    }
}

/// Accessors for [`OpenUiProgram`].
impl OpenUiProgram {
    /// Returns the resolved entry binding identifier (`"root"` when present).
    ///
    /// # Returns
    ///
    /// - `&str` - Entry identifier.
    #[must_use]
    pub fn entry_ident(&self) -> &str {
        let Self { entry_ident, .. } = self;
        entry_ident
    }

    /// Returns the map of hoisted statement bindings.
    ///
    /// # Returns
    ///
    /// - `&BTreeMap<String, OpenUiExpr>` - Hoisted bindings map.
    #[must_use]
    pub fn bindings(&self) -> &BTreeMap<String, OpenUiExpr> {
        let Self { bindings, .. } = self;
        bindings
    }

    /// Returns non-fatal parse diagnostics collected during parsing.
    ///
    /// # Returns
    ///
    /// - `&[String]` - Diagnostic slice.
    #[must_use]
    pub fn problems(&self) -> &[String] {
        let Self { problems, .. } = self;
        problems
    }
}

/// Recursive-descent expression parser methods for [`OpenUiTokenCursor`].
impl<'a> OpenUiTokenCursor<'a> {
    /// Peeks the current token without advancing.
    ///
    /// # Returns
    ///
    /// - `Option<&'a OpenUiToken>` - Current token reference or `None` at EOF.
    fn peek(&self) -> Option<&'a OpenUiToken> {
        let Self { tokens, pos } = self;
        tokens.get(*pos)
    }

    /// Consumes and returns the current token.
    ///
    /// # Returns
    ///
    /// - `Option<&'a OpenUiToken>` - Consumed token or `None` at EOF.
    fn next_tok(&mut self) -> Option<&'a OpenUiToken> {
        let Self { tokens, pos } = self;
        let tok: Option<&'a OpenUiToken> = tokens.get(*pos);
        if tok.is_some() {
            *pos += 1;
        }
        tok
    }

    /// Parses one OpenUI-Lang expression.
    ///
    /// # Returns
    ///
    /// - `Result<OpenUiExpr, String>` - Parsed AST expression or syntax error.
    pub(crate) fn parse_expr(&mut self) -> Result<OpenUiExpr, String> {
        let Some(tok) = self.next_tok() else {
            return Err("unexpected end of OpenUI-Lang expression".to_string());
        };
        match tok {
            OpenUiToken::String(s) => Ok(OpenUiExpr::String(s.clone())),
            OpenUiToken::Number(n) => Ok(OpenUiExpr::Number(*n)),
            OpenUiToken::Bool(b) => Ok(OpenUiExpr::Bool(*b)),
            OpenUiToken::Null => Ok(OpenUiExpr::Null),
            OpenUiToken::Ident(name) => {
                if self.peek() == Some(&OpenUiToken::LParen) {
                    let _: Option<&'a OpenUiToken> = self.next_tok();
                    let args: Vec<OpenUiExpr> = self.parse_delimited_list(&OpenUiToken::RParen)?;
                    Ok(OpenUiExpr::Call {
                        name: name.clone(),
                        args,
                    })
                } else {
                    Ok(OpenUiExpr::Ident(name.clone()))
                }
            }
            OpenUiToken::Action(name) => {
                let args: Vec<OpenUiExpr> = if self.peek() == Some(&OpenUiToken::LParen) {
                    let _: Option<&'a OpenUiToken> = self.next_tok();
                    self.parse_delimited_list(&OpenUiToken::RParen)?
                } else {
                    Vec::new()
                };
                Ok(OpenUiExpr::Action {
                    name: name.clone(),
                    args,
                })
            }
            OpenUiToken::LBracket => {
                let items: Vec<OpenUiExpr> = self.parse_delimited_list(&OpenUiToken::RBracket)?;
                Ok(OpenUiExpr::Array(items))
            }
            OpenUiToken::LBrace => self.parse_object(),
            other => Err(format!("unexpected OpenUI-Lang token `{other:?}`")),
        }
    }

    /// Parses a comma-separated expression list terminated by `closing`.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiToken` - Expected closing delimiter token (`RParen` or `RBracket`).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<OpenUiExpr>, String>` - Parsed argument or array items.
    fn parse_delimited_list(&mut self, closing: &OpenUiToken) -> Result<Vec<OpenUiExpr>, String> {
        let mut items: Vec<OpenUiExpr> = Vec::new();
        while let Some(tok) = self.peek() {
            if tok == closing {
                let _: Option<&'a OpenUiToken> = self.next_tok();
                return Ok(items);
            }
            let expr: OpenUiExpr = self.parse_expr()?;
            items.push(expr);
            if self.peek() == Some(&OpenUiToken::Comma) {
                let _: Option<&'a OpenUiToken> = self.next_tok();
            } else if self.peek() == Some(closing) {
                let _: Option<&'a OpenUiToken> = self.next_tok();
                return Ok(items);
            } else {
                return Err(format!("expected `,` or `{closing:?}` in OpenUI-Lang list"));
            }
        }
        Err(format!("unclosed OpenUI-Lang delimiter `{closing:?}`"))
    }

    /// Parses a `{key: value, ...}` map expression after consuming `{`.
    ///
    /// # Returns
    ///
    /// - `Result<OpenUiExpr, String>` - Parsed map expression.
    fn parse_object(&mut self) -> Result<OpenUiExpr, String> {
        let mut map: BTreeMap<String, OpenUiExpr> = BTreeMap::new();
        while let Some(tok) = self.peek() {
            if *tok == OpenUiToken::RBrace {
                let _: Option<&'a OpenUiToken> = self.next_tok();
                return Ok(OpenUiExpr::Object(map));
            }
            let key: String = match self.next_tok() {
                Some(OpenUiToken::Ident(k)) | Some(OpenUiToken::String(k)) => k.clone(),
                other => {
                    return Err(format!(
                        "expected object key in OpenUI-Lang, found `{other:?}`"
                    ));
                }
            };
            if self.next_tok() != Some(&OpenUiToken::Colon) {
                return Err(format!("expected `:` after key `{key}` in OpenUI-Lang"));
            }
            let val: OpenUiExpr = self.parse_expr()?;
            let _: Option<OpenUiExpr> = map.insert(key, val);
            if self.peek() == Some(&OpenUiToken::Comma) {
                let _: Option<&'a OpenUiToken> = self.next_tok();
            } else if self.peek() == Some(&OpenUiToken::RBrace) {
                let _: Option<&'a OpenUiToken> = self.next_tok();
                return Ok(OpenUiExpr::Object(map));
            } else {
                return Err("expected `,` or `}` in OpenUI-Lang object".to_string());
            }
        }
        Err("unclosed `{` in OpenUI-Lang object".to_string())
    }
}

/// AST-to-`EuvDynamicNode` compiler helpers for [`OpenUiCompileCtx`].
impl OpenUiCompileCtx {
    /// Dereferences hoisted identifier chains up to `MAX_OPENUI_EVAL_DEPTH`.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Source expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Option<OpenUiExpr>` - Resolved expression or `None` when unresolved/cyclic.
    fn resolve_expr(&self, expr: &OpenUiExpr, depth: usize) -> Option<OpenUiExpr> {
        if depth >= MAX_OPENUI_EVAL_DEPTH {
            return None;
        }
        let Self { bindings, .. } = self;
        match expr {
            OpenUiExpr::Ident(name) => {
                let target: &OpenUiExpr = bindings.get(name)?;
                self.resolve_expr(target, depth + 1)
            }
            other => Some(other.clone()),
        }
    }

    /// Resolves `expr` into a display string when primitive or hoisted literal.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Source expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Resolved string representation.
    pub(crate) fn resolve_string(&self, expr: &OpenUiExpr, depth: usize) -> Option<String> {
        let resolved: OpenUiExpr = self.resolve_expr(expr, depth)?;
        match resolved {
            OpenUiExpr::String(s) => Some(s),
            OpenUiExpr::Number(n) => {
                if (n - n.trunc()).abs() < 1.0e-9 {
                    Some(format!("{}", n as i64))
                } else {
                    Some(format!("{n}"))
                }
            }
            OpenUiExpr::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    }

    /// Resolves `expr` into an `f64` number when numeric.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Source expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Parsed number.
    fn resolve_number(&self, expr: &OpenUiExpr, depth: usize) -> Option<f64> {
        match self.resolve_expr(expr, depth)? {
            OpenUiExpr::Number(n) => Some(n),
            OpenUiExpr::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
    }

    /// Resolves `expr` into a `bool`.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Source expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Resolved boolean.
    fn resolve_bool(&self, expr: &OpenUiExpr, depth: usize) -> Option<bool> {
        match self.resolve_expr(expr, depth)? {
            OpenUiExpr::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// Converts an AST expression into a `serde_json::Value` for initial state maps and action payloads.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Source expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `serde_json::Value` - Equivalent JSON value.
    pub(crate) fn expr_to_json(&self, expr: &OpenUiExpr, depth: usize) -> serde_json::Value {
        let Some(resolved) = self.resolve_expr(expr, depth) else {
            return serde_json::Value::Null;
        };
        match resolved {
            OpenUiExpr::String(s) => serde_json::Value::String(s),
            OpenUiExpr::Number(n) => dynamic_f64_to_json(n),
            OpenUiExpr::Bool(b) => serde_json::Value::Bool(b),
            OpenUiExpr::Null => serde_json::Value::Null,
            OpenUiExpr::Array(items) => serde_json::Value::Array(
                items
                    .iter()
                    .map(|item: &OpenUiExpr| self.expr_to_json(item, depth + 1))
                    .collect(),
            ),
            OpenUiExpr::Object(map) => {
                let mut out: Map<String, serde_json::Value> = Map::new();
                for (k, v) in map {
                    let _: Option<serde_json::Value> =
                        out.insert(k, self.expr_to_json(&v, depth + 1));
                }
                serde_json::Value::Object(out)
            }
            OpenUiExpr::Ident(id) => serde_json::Value::String(id),
            OpenUiExpr::Call { name, .. } | OpenUiExpr::Action { name, .. } => {
                serde_json::Value::String(name)
            }
        }
    }

    /// Resolves an array argument or single child expression into a list of compiled [`EuvDynamicNode`] children.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Array or single child expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvDynamicNode>` - Compiled non-empty child nodes.
    fn compile_children(&mut self, expr: &OpenUiExpr, depth: usize) -> Vec<EuvDynamicNode> {
        let Some(resolved) = self.resolve_expr(expr, depth) else {
            return Vec::new();
        };
        match resolved {
            OpenUiExpr::Array(items) => items
                .iter()
                .filter_map(|item: &OpenUiExpr| self.compile_node(item, depth + 1))
                .collect(),
            single => self.compile_node(&single, depth + 1).into_iter().collect(),
        }
    }

    /// Registers an `@Action(...)` expression into `self.handlers`, returning its generated handler key.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Action expression (`@ToAssistant`, `@Set`, `@Increment`, `@Toggle`, `@Copy`, `@OpenUrl`, `@Toast`, `@Reset`).
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `String` - Handler key registered in `self.handlers` (empty if not an action).
    fn register_action(&mut self, expr: &OpenUiExpr, depth: usize) -> String {
        let Some(resolved) = self.resolve_expr(expr, depth) else {
            return String::new();
        };
        let OpenUiExpr::Action { name, args } = resolved else {
            return String::new();
        };
        let op: DynamicLogicOp = match name.to_ascii_lowercase().as_str() {
            "toassistant" | "sendprompt" | "prompt" | "send" => {
                let prompt: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                DynamicLogicOp::SendPrompt {
                    prompt_expr: prompt,
                }
            }
            "set" => {
                let key: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_else(|| "value".to_string());
                let val_json: serde_json::Value = args
                    .get(1)
                    .map(|a: &OpenUiExpr| self.expr_to_json(a, depth + 1))
                    .unwrap_or(serde_json::Value::Null);
                DynamicLogicOp::SetState {
                    key,
                    value: val_json,
                }
            }
            "increment" | "inc" => {
                let key: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_else(|| "count".to_string());
                let delta: f64 = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(1.0);
                DynamicLogicOp::Increment { key, delta }
            }
            OPENUI_KW_TOGGLE => {
                let key: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_else(|| OPENUI_KW_ENABLED.to_string());
                DynamicLogicOp::ToggleState { key }
            }
            "copy" | "copytext" => {
                let text: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                DynamicLogicOp::CopyText { text_expr: text }
            }
            "openurl" | "openwebview" => {
                let url: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let title: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_else(|| DEFAULT_DYNAMIC_WEBVIEW_TITLE.to_string());
                DynamicLogicOp::OpenWebView {
                    url_expr: url,
                    title_expr: title,
                }
            }
            "reset" | "resetstate" => DynamicLogicOp::ResetState,
            OPENUI_KW_SCRIPT => {
                let code: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                DynamicLogicOp::RunScript { code }
            }
            _ => {
                let Self { handlers, .. } = self;
                if handlers.contains_key(&name) {
                    return name;
                }
                let msg: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_else(|| format!("Action @{name} triggered"));
                DynamicLogicOp::Toast { message_expr: msg }
            }
        };
        let Self {
            next_action_id,
            handlers,
            ..
        } = self;
        *next_action_id += 1;
        let action_id: String = format!("openui_act_{}", *next_action_id);
        let _: Option<Vec<DynamicLogicOp>> = handlers.insert(action_id.clone(), vec![op]);
        action_id
    }

    /// Registers top-level named `ident = Script("""...""")` bindings as callable sandboxed handler pipelines before compiling UI nodes.
    pub(crate) fn register_named_script_handlers(&mut self) {
        let candidates: Vec<(String, OpenUiExpr)> = {
            let Self { bindings, .. } = self;
            bindings
                .iter()
                .filter_map(|(name, expr): (&String, &OpenUiExpr)| {
                    if let OpenUiExpr::Call {
                        name: call_name,
                        args,
                    } = expr
                        && call_name.eq_ignore_ascii_case(OPENUI_KW_SCRIPT)
                        && let Some(first_arg) = args.first()
                    {
                        Some((name.clone(), first_arg.clone()))
                    } else {
                        None
                    }
                })
                .collect()
        };
        let mut script_pairs: Vec<(String, String)> = Vec::new();
        for (name, first_arg) in candidates.into_iter() {
            if let Some(code) = self.resolve_string(&first_arg, 0)
                && !code.trim().is_empty()
            {
                script_pairs.push((name, code));
            }
        }
        let Self { handlers, .. } = self;
        for (name, code) in script_pairs.into_iter() {
            let _: Option<Vec<DynamicLogicOp>> =
                handlers.insert(name, vec![DynamicLogicOp::RunScript { code }]);
        }
    }

    /// Resolves an interactive canvas handler reference (`@tick`, `Script("...")`, or raw script string) into a registered handler key.
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Option map expression for `on_tick`, `on_key`, `on_pointer_down`, or `on_pointer_move`.
    /// - `usize` - Current AST recursion depth.
    ///
    /// # Returns
    ///
    /// - `String` - Registered handler key inside `LiveEuvApp::handlers`, or empty string when omitted.
    fn resolve_canvas_handler_ref(&mut self, expr: &OpenUiExpr, depth: usize) -> String {
        if matches!(expr, OpenUiExpr::Action { .. }) {
            return self.register_action(expr, depth);
        }
        if let Some(resolved) = self.resolve_expr(expr, depth) {
            match resolved {
                OpenUiExpr::Action { .. } => {
                    return self.register_action(&resolved, depth);
                }
                OpenUiExpr::Call { name, args } if name.eq_ignore_ascii_case(OPENUI_KW_SCRIPT) => {
                    let code: String = args
                        .first()
                        .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth + 1))
                        .unwrap_or_default();
                    if !code.trim().is_empty() {
                        let Self {
                            next_action_id,
                            handlers,
                            ..
                        } = self;
                        *next_action_id += 1;
                        let hid: String = format!("openui_script_{}", *next_action_id);
                        let _: Option<Vec<DynamicLogicOp>> =
                            handlers.insert(hid.clone(), vec![DynamicLogicOp::RunScript { code }]);
                        return hid;
                    }
                }
                OpenUiExpr::String(raw) => {
                    let trimmed: &str = raw.trim();
                    if trimmed.is_empty() {
                        return String::new();
                    }
                    let Self {
                        next_action_id,
                        handlers,
                        ..
                    } = self;
                    if handlers.contains_key(trimmed) {
                        return trimmed.to_string();
                    }
                    *next_action_id += 1;
                    let hid: String = format!("openui_script_{}", *next_action_id);
                    let _: Option<Vec<DynamicLogicOp>> = handlers.insert(
                        hid.clone(),
                        vec![DynamicLogicOp::RunScript {
                            code: trimmed.to_string(),
                        }],
                    );
                    return hid;
                }
                _ => {}
            }
        }
        String::new()
    }

    /// Extracts an optional trailing property map `{...}` from a component call argument list.
    ///
    /// # Arguments
    ///
    /// - `&[OpenUiExpr]` - Component call arguments.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `BTreeMap<String, OpenUiExpr>` - Extracted options map (empty when absent).
    fn trailing_options(&self, args: &[OpenUiExpr], depth: usize) -> BTreeMap<String, OpenUiExpr> {
        args.last()
            .and_then(|last: &OpenUiExpr| self.resolve_expr(last, depth))
            .and_then(|expr: OpenUiExpr| match expr {
                OpenUiExpr::Object(map) => Some(map),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Compiles one OpenUI-Lang expression into a native [`EuvDynamicNode`].
    ///
    /// # Arguments
    ///
    /// - `&OpenUiExpr` - Source AST expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Option<EuvDynamicNode>` - Compiled native node or `None` when unresolved mid-stream.
    pub(crate) fn compile_node(
        &mut self,
        expr: &OpenUiExpr,
        depth: usize,
    ) -> Option<EuvDynamicNode> {
        if depth >= MAX_OPENUI_EVAL_DEPTH {
            return None;
        }
        let resolved: OpenUiExpr = match self.resolve_expr(expr, depth) {
            Some(r) => r,
            None => {
                let Self { streaming, .. } = self;
                if *streaming {
                    return None;
                }
                return None;
            }
        };
        match resolved {
            OpenUiExpr::String(text) => Some(EuvDynamicNode::Text {
                id: String::new(),
                text,
                muted: false,
                monospace: false,
                on_click_action: String::new(),
            }),
            OpenUiExpr::Call { name, args } => self.compile_call(&name, &args, depth),
            _ => None,
        }
    }

    /// Compiles a named OpenUI-Lang component call into its native [`EuvDynamicNode`] counterpart.
    ///
    /// # Arguments
    ///
    /// - `&str` - Component name (case-insensitive).
    /// - `&[OpenUiExpr]` - Ordered call arguments.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Option<EuvDynamicNode>` - Compiled node.
    fn compile_call(
        &mut self,
        name: &str,
        args: &[OpenUiExpr],
        depth: usize,
    ) -> Option<EuvDynamicNode> {
        let opts: BTreeMap<String, OpenUiExpr> = self.trailing_options(args, depth);
        let name_lc: String = name.trim().to_ascii_lowercase();
        match name_lc.as_str() {
            "stack" | "column" | "vstack" => {
                let children: Vec<EuvDynamicNode> = args
                    .first()
                    .map(|a: &OpenUiExpr| self.compile_children(a, depth))
                    .unwrap_or_default();
                let dir_str: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .or_else(|| {
                        opts.get("direction")
                            .and_then(|v: &OpenUiExpr| self.resolve_string(v, depth))
                    })
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let gap: f32 = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .or_else(|| {
                        opts.get("gap")
                            .and_then(|v: &OpenUiExpr| self.resolve_number(v, depth))
                    })
                    .map(|v: f64| v as f32)
                    .unwrap_or(DEFAULT_DYNAMIC_NODE_GAP_PX);
                if dir_str == "row" || dir_str == "horizontal" {
                    Some(EuvDynamicNode::Row {
                        id: String::new(),
                        gap,
                        wrap: opts
                            .get(OPENUI_KW_WRAP)
                            .and_then(|v: &OpenUiExpr| self.resolve_bool(v, depth))
                            .unwrap_or(true),
                        on_click_action: String::new(),
                        children,
                    })
                } else {
                    Some(EuvDynamicNode::Column {
                        id: String::new(),
                        gap,
                        on_click_action: String::new(),
                        children,
                    })
                }
            }
            "row" | "hstack" | "buttons" => {
                let children: Vec<EuvDynamicNode> = args
                    .first()
                    .map(|a: &OpenUiExpr| self.compile_children(a, depth))
                    .unwrap_or_default();
                let gap: f32 = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .or_else(|| {
                        opts.get("gap")
                            .and_then(|v: &OpenUiExpr| self.resolve_number(v, depth))
                    })
                    .map(|v: f64| v as f32)
                    .unwrap_or(DEFAULT_DYNAMIC_NODE_GAP_PX);
                Some(EuvDynamicNode::Row {
                    id: String::new(),
                    gap,
                    wrap: opts
                        .get(OPENUI_KW_WRAP)
                        .and_then(|v: &OpenUiExpr| self.resolve_bool(v, depth))
                        .unwrap_or(true),
                    on_click_action: String::new(),
                    children,
                })
            }
            "grid" => {
                let children: Vec<EuvDynamicNode> = args
                    .first()
                    .map(|a: &OpenUiExpr| self.compile_children(a, depth))
                    .unwrap_or_default();
                let columns: usize = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .or_else(|| {
                        opts.get("columns")
                            .and_then(|v: &OpenUiExpr| self.resolve_number(v, depth))
                    })
                    .map(|v: f64| (v as usize).clamp(1, 6))
                    .unwrap_or(DEFAULT_DYNAMIC_GRID_COLUMNS);
                let gap: f32 = opts
                    .get("gap")
                    .and_then(|v: &OpenUiExpr| self.resolve_number(v, depth))
                    .map(|v: f64| v as f32)
                    .unwrap_or(DEFAULT_DYNAMIC_NODE_GAP_PX);
                Some(EuvDynamicNode::Grid {
                    columns,
                    gap,
                    children,
                })
            }
            "card" => {
                let (title, subtitle, children): (String, String, Vec<EuvDynamicNode>) =
                    if let Some(first) = args.first()
                        && let Some(t) = self.resolve_string(first, depth)
                    {
                        let second_is_children: bool = args
                            .get(1)
                            .and_then(|a: &OpenUiExpr| self.resolve_expr(a, depth))
                            .is_some_and(|e: OpenUiExpr| {
                                matches!(e, OpenUiExpr::Array(_) | OpenUiExpr::Call { .. })
                            });
                        if second_is_children {
                            let ch: Vec<EuvDynamicNode> = args
                                .get(1)
                                .map(|a: &OpenUiExpr| self.compile_children(a, depth))
                                .unwrap_or_default();
                            (t, String::new(), ch)
                        } else {
                            let sub: String = args
                                .get(1)
                                .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                                .unwrap_or_default();
                            let ch: Vec<EuvDynamicNode> = args
                                .get(2)
                                .map(|a: &OpenUiExpr| self.compile_children(a, depth))
                                .unwrap_or_default();
                            (t, sub, ch)
                        }
                    } else {
                        let ch: Vec<EuvDynamicNode> = args
                            .first()
                            .map(|a: &OpenUiExpr| self.compile_children(a, depth))
                            .unwrap_or_default();
                        (String::new(), String::new(), ch)
                    };
                Some(EuvDynamicNode::Card {
                    id: String::new(),
                    title,
                    subtitle,
                    on_click_action: String::new(),
                    children,
                })
            }
            "heading" | "title" | "cardheader" => {
                let text: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let level: u8 = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| (v as u8).clamp(1, 4))
                    .unwrap_or(DEFAULT_DYNAMIC_HEADING_LEVEL);
                Some(EuvDynamicNode::Heading { text, level })
            }
            "text" | "textcontent" => {
                let text: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let style_hint: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let muted: bool = style_hint.contains(OPENUI_KW_MUTED)
                    || opts
                        .get(OPENUI_KW_MUTED)
                        .and_then(|v: &OpenUiExpr| self.resolve_bool(v, depth))
                        .unwrap_or(false);
                let monospace: bool = style_hint.contains("mono")
                    || style_hint.contains(OPENUI_KW_CODE)
                    || opts
                        .get("monospace")
                        .and_then(|v: &OpenUiExpr| self.resolve_bool(v, depth))
                        .unwrap_or(false);
                Some(EuvDynamicNode::Text {
                    id: String::new(),
                    text,
                    muted,
                    monospace,
                    on_click_action: String::new(),
                })
            }
            "badge" | "tag" => {
                let label: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let tone: DynamicTone = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .map(|s: String| parse_openui_tone(&s))
                    .unwrap_or(DynamicTone::Neutral);
                Some(EuvDynamicNode::Badge {
                    id: String::new(),
                    label,
                    tone,
                    on_click_action: String::new(),
                })
            }
            "metric" | "stat" => {
                let label: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let value: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let tone: DynamicTone = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .map(|s: String| parse_openui_tone(&s))
                    .unwrap_or(DynamicTone::Primary);
                Some(EuvDynamicNode::Card {
                    id: String::new(),
                    title: label,
                    subtitle: String::new(),
                    on_click_action: String::new(),
                    children: vec![EuvDynamicNode::Badge {
                        id: String::new(),
                        label: value,
                        tone,
                        on_click_action: String::new(),
                    }],
                })
            }
            "alert" | "callout" => {
                let title: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let description: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let tone: DynamicTone = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .map(|s: String| parse_openui_tone(&s))
                    .unwrap_or(DynamicTone::Neutral);
                Some(EuvDynamicNode::Alert {
                    title,
                    description,
                    tone,
                })
            }
            "progress" => {
                let value_expr: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| "0".to_string());
                let label: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                Some(EuvDynamicNode::Progress { value_expr, label })
            }
            "divider" | "separator" => Some(EuvDynamicNode::Divider),
            "button" => {
                let label: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| "Action".to_string());
                let action_id: String = args
                    .get(1)
                    .map(|a: &OpenUiExpr| self.register_action(a, depth))
                    .unwrap_or_default();
                let variant: DynamicButtonVariant = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .or_else(|| {
                        opts.get("variant")
                            .and_then(|v: &OpenUiExpr| self.resolve_string(v, depth))
                    })
                    .map(|s: String| parse_openui_button_variant(&s))
                    .unwrap_or(DynamicButtonVariant::Outline);
                Some(EuvDynamicNode::Button {
                    id: String::new(),
                    label,
                    variant,
                    action_id,
                    payload: serde_json::Value::Null,
                })
            }
            OPENUI_KW_INPUT => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| OPENUI_KW_INPUT.to_string());
                let placeholder: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                Some(EuvDynamicNode::Input {
                    state_key,
                    placeholder,
                })
            }
            "switch" | OPENUI_KW_TOGGLE => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| OPENUI_KW_ENABLED.to_string());
                let label: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| state_key.clone());
                Some(EuvDynamicNode::Switch { state_key, label })
            }
            "slider" => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| "value".to_string());
                let min: f32 = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| v as f32)
                    .unwrap_or(0.0);
                let max: f32 = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| v as f32)
                    .unwrap_or(DEFAULT_DYNAMIC_SLIDER_MAX);
                let step: f32 = args
                    .get(3)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| v as f32)
                    .unwrap_or(DEFAULT_DYNAMIC_SLIDER_STEP);
                Some(EuvDynamicNode::Slider {
                    state_key,
                    min,
                    max,
                    step,
                })
            }
            "select" => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| "choice".to_string());
                let options: Vec<String> = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_expr(a, depth))
                    .and_then(|e: OpenUiExpr| match e {
                        OpenUiExpr::Array(items) => Some(
                            items
                                .iter()
                                .filter_map(|it: &OpenUiExpr| self.resolve_string(it, depth + 1))
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                Some(EuvDynamicNode::Select { state_key, options })
            }
            OPENUI_KW_CODE | "codeblock" => {
                let code: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let language: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let filename: String = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                Some(EuvDynamicNode::CodeBlock {
                    filename,
                    language,
                    code,
                })
            }
            "markdown" => {
                let source: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                Some(EuvDynamicNode::Markdown { source })
            }
            "mermaid" => {
                let source: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                Some(EuvDynamicNode::Mermaid { source })
            }
            "chart" => {
                let kind: DynamicChartKind = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .map(|s: String| parse_openui_chart_kind(&s))
                    .unwrap_or(DynamicChartKind::Bar);
                let title: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let values: Vec<f32> = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_expr(a, depth))
                    .and_then(|e: OpenUiExpr| match e {
                        OpenUiExpr::Array(items) => Some(
                            items
                                .iter()
                                .filter_map(|it: &OpenUiExpr| self.resolve_number(it, depth + 1))
                                .map(|n: f64| n as f32)
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                let labels: Vec<String> = args
                    .get(3)
                    .and_then(|a: &OpenUiExpr| self.resolve_expr(a, depth))
                    .and_then(|e: OpenUiExpr| match e {
                        OpenUiExpr::Array(items) => Some(
                            items
                                .iter()
                                .filter_map(|it: &OpenUiExpr| self.resolve_string(it, depth + 1))
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                let points: Vec<DynamicChartDatum> = values
                    .into_iter()
                    .enumerate()
                    .map(|(idx, value): (usize, f32)| {
                        let lbl: String = labels
                            .get(idx)
                            .cloned()
                            .unwrap_or_else(|| format!("#{}", idx + 1));
                        DynamicChartDatum::new(lbl, value)
                    })
                    .collect();
                Some(EuvDynamicNode::Chart {
                    title,
                    kind,
                    points,
                })
            }
            "table" => {
                let columns: Vec<String> = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_expr(a, depth))
                    .and_then(|e: OpenUiExpr| match e {
                        OpenUiExpr::Array(items) => Some(
                            items
                                .iter()
                                .filter_map(|it: &OpenUiExpr| self.resolve_string(it, depth + 1))
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                let rows: Vec<Vec<String>> = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_expr(a, depth))
                    .and_then(|e: OpenUiExpr| match e {
                        OpenUiExpr::Array(row_items) => Some(
                            row_items
                                .iter()
                                .filter_map(|row_expr: &OpenUiExpr| {
                                    match self.resolve_expr(row_expr, depth + 1)? {
                                        OpenUiExpr::Array(cells) => Some(
                                            cells
                                                .iter()
                                                .map(|c: &OpenUiExpr| {
                                                    self.resolve_string(c, depth + 2)
                                                        .unwrap_or_default()
                                                })
                                                .collect(),
                                        ),
                                        _ => None,
                                    }
                                })
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                Some(EuvDynamicNode::Table { columns, rows })
            }
            "keyvalues" | "descriptions" => {
                let title: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let items: Vec<DynamicKeyValue> = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_expr(a, depth))
                    .and_then(|e: OpenUiExpr| match e {
                        OpenUiExpr::Object(map) => Some(
                            map.into_iter()
                                .map(|(k, v): (String, OpenUiExpr)| {
                                    let val_s: String =
                                        self.resolve_string(&v, depth + 1).unwrap_or_default();
                                    DynamicKeyValue::new(k, val_s)
                                })
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                Some(EuvDynamicNode::KeyValues { title, items })
            }
            "webview" => {
                let url: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_default();
                let title: String = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| DEFAULT_DYNAMIC_WEBVIEW_TITLE.to_string());
                let height_px: f32 = args
                    .get(2)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| {
                        (v as f32)
                            .clamp(MIN_DYNAMIC_WEBVIEW_HEIGHT_PX, MAX_DYNAMIC_WEBVIEW_HEIGHT_PX)
                    })
                    .unwrap_or(DEFAULT_DYNAMIC_WEBVIEW_HEIGHT_PX);
                let auto_open_sheet: bool = args
                    .get(3)
                    .and_then(|a: &OpenUiExpr| self.resolve_bool(a, depth))
                    .unwrap_or(false);
                Some(EuvDynamicNode::WebView {
                    title,
                    url,
                    height_px,
                    auto_open_sheet,
                })
            }
            OPENUI_KW_GAME_CANVAS | OPENUI_KW_CANVAS2D | OPENUI_KW_CANVAS => {
                let width: f32 = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| (v as f32).clamp(80.0, 960.0))
                    .unwrap_or_else(default_canvas_width_px);
                let height: f32 = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| (v as f32).clamp(40.0, 640.0))
                    .unwrap_or_else(default_canvas_height_px);
                let opts: BTreeMap<String, OpenUiExpr> = self.trailing_options(args, depth);
                let background: String = opts
                    .get(OPENUI_OPT_BG)
                    .or_else(|| opts.get(OPENUI_OPT_BACKGROUND))
                    .and_then(|e: &OpenUiExpr| self.resolve_string(e, depth + 1))
                    .unwrap_or_default();
                let draw_script: String = opts
                    .get(OPENUI_OPT_DRAW)
                    .and_then(|e: &OpenUiExpr| self.resolve_string(e, depth + 1))
                    .unwrap_or_default();
                let on_tick_handler: String = opts
                    .get(OPENUI_OPT_ON_TICK)
                    .map(|e: &OpenUiExpr| self.resolve_canvas_handler_ref(e, depth + 1))
                    .unwrap_or_default();
                let on_key_handler: String = opts
                    .get(OPENUI_OPT_ON_KEY)
                    .map(|e: &OpenUiExpr| self.resolve_canvas_handler_ref(e, depth + 1))
                    .unwrap_or_default();
                let on_pointer_down_handler: String = opts
                    .get(OPENUI_OPT_ON_POINTER_DOWN)
                    .or_else(|| opts.get(OPENUI_OPT_ON_POINTER))
                    .map(|e: &OpenUiExpr| self.resolve_canvas_handler_ref(e, depth + 1))
                    .unwrap_or_default();
                let on_pointer_move_handler: String = opts
                    .get(OPENUI_OPT_ON_POINTER_MOVE)
                    .map(|e: &OpenUiExpr| self.resolve_canvas_handler_ref(e, depth + 1))
                    .unwrap_or_default();
                let explicit_tick_ms: Option<u32> = opts
                    .get(OPENUI_OPT_TICK_MS)
                    .and_then(|e: &OpenUiExpr| self.resolve_number(e, depth + 1))
                    .map(|ms: f64| (ms.round() as u32).clamp(16, 1000));
                let fps_tick_ms: Option<u32> = opts
                    .get(OPENUI_OPT_FPS)
                    .and_then(|e: &OpenUiExpr| self.resolve_number(e, depth + 1))
                    .filter(|fps: &f64| *fps > 0.0)
                    .map(|fps: f64| ((1000.0 / fps).round() as u32).clamp(16, 1000));
                let tick_ms: u32 = explicit_tick_ms.or(fps_tick_ms).unwrap_or({
                    if on_tick_handler.is_empty() {
                        0
                    } else {
                        OPENUI_DEFAULT_GAME_TICK_MS
                    }
                });
                let interactive_controls: bool = opts
                    .get(OPENUI_OPT_CONTROLS)
                    .and_then(|e: &OpenUiExpr| self.resolve_bool(e, depth + 1))
                    .unwrap_or(!on_tick_handler.is_empty() || !on_key_handler.is_empty());
                Some(EuvDynamicNode::Canvas2d {
                    width,
                    height,
                    background,
                    commands: Vec::new(),
                    draw_script,
                    on_tick_handler,
                    tick_ms,
                    on_key_handler,
                    on_pointer_down_handler,
                    on_pointer_move_handler,
                    interactive_controls,
                })
            }
            "scroll" => {
                let children: Vec<EuvDynamicNode> = args
                    .first()
                    .map(|a: &OpenUiExpr| self.compile_children(a, depth))
                    .unwrap_or_default();
                let max_height_px: f32 = args
                    .get(1)
                    .and_then(|a: &OpenUiExpr| self.resolve_number(a, depth))
                    .map(|v: f64| v as f32)
                    .unwrap_or(DEFAULT_DYNAMIC_SCROLL_MAX_HEIGHT_PX);
                Some(EuvDynamicNode::Scroll {
                    id: String::new(),
                    max_height_px,
                    scroll_state_key: String::new(),
                    on_scroll_action: String::new(),
                    children,
                })
            }
            _ => {
                let fallback_text: String = args
                    .first()
                    .and_then(|a: &OpenUiExpr| self.resolve_string(a, depth))
                    .unwrap_or_else(|| name.to_string());
                Some(EuvDynamicNode::Text {
                    id: String::new(),
                    text: fallback_text,
                    muted: false,
                    monospace: false,
                    on_click_action: String::new(),
                })
            }
        }
    }
}
