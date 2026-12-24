use super::*;

/// Public static sandboxed micro-VM entrypoints for executing dynamic logic and 2D canvas draw scripts.
impl DynamicScriptVm {
    /// Lexes and parses `code` once into a reusable [`CompiledScript`] AST within sandbox byte and nesting limits.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    ///
    /// # Returns
    ///
    /// - `Result<CompiledScript, String>` - Compiled script AST or syntax/limit diagnostic.
    pub fn compile(code: &str) -> Result<CompiledScript, String> {
        let tokens: Vec<ScriptToken> = lex_script_source(code)?;
        let mut parser: ScriptParser<'_> = ScriptParser {
            tokens: tokens.as_slice(),
            pos: 0,
            depth: 0,
        };
        let stmts: Vec<ScriptStmt> = parser.parse_program()?;
        Ok(CompiledScript { stmts })
    }

    /// Executes a pre-compiled [`CompiledScript`] against `state` and `event`, returning mutated state, return value, toast, and canvas draw commands.
    ///
    /// # Arguments
    ///
    /// - `&CompiledScript` - Pre-parsed sandboxed script AST.
    /// - `&BTreeMap<String, serde_json::Value>` - Initial reactive state map (`state.*`).
    /// - `&BTreeMap<String, serde_json::Value>` - Event payload map (`event.*`).
    /// - `(f32, f32)` - Logical canvas dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicScriptExecResult, String>` - Execution outcome or safety diagnostic.
    pub fn execute_compiled(
        script: &CompiledScript,
        state: &BTreeMap<String, serde_json::Value>,
        event: &BTreeMap<String, serde_json::Value>,
        canvas_size: (f32, f32),
    ) -> Result<DynamicScriptExecResult, String> {
        let seed: u64 = state
            .get(SCRIPT_STATE_RNG_KEY)
            .and_then(|v: &serde_json::Value| v.as_u64())
            .filter(|n: &u64| *n != 0)
            .unwrap_or(SCRIPT_DEFAULT_RNG_SEED);
        let safe_w: f32 = if canvas_size.0 > 0.0 && canvas_size.0.is_finite() {
            canvas_size.0
        } else {
            SCRIPT_VM_DEFAULT_CANVAS_W
        };
        let safe_h: f32 = if canvas_size.1 > 0.0 && canvas_size.1.is_finite() {
            canvas_size.1
        } else {
            SCRIPT_VM_DEFAULT_CANVAS_H
        };
        let mut env: ScriptExecEnv<'_> = ScriptExecEnv {
            state: Cow::Borrowed(state),
            event,
            scopes: vec![BTreeMap::new()],
            canvas_size: (safe_w, safe_h),
            draw_commands: Vec::new(),
            toast_message: None,
            rng_state: seed,
            steps: 0,
            depth: 0,
        };
        let flow: ScriptFlow = env.exec_block(&script.stmts)?;
        if env.rng_state != seed {
            let _: Option<serde_json::Value> = env.state.to_mut().insert(
                SCRIPT_STATE_RNG_KEY.to_string(),
                serde_json::Value::from(env.rng_state),
            );
        }
        let return_value: Option<serde_json::Value> = match flow {
            ScriptFlow::Return(val) => Some(val),
            _ => None,
        };
        Ok(DynamicScriptExecResult {
            next_state: env.state.into_owned(),
            return_value,
            toast_message: env.toast_message,
            draw_commands: env.draw_commands,
            steps_used: env.steps,
        })
    }

    /// Evaluates a pre-compiled read-only draw script against live reactive `state` without cloning `state` unless mutated.
    ///
    /// # Arguments
    ///
    /// - `&CompiledScript` - Pre-parsed sandboxed draw script AST.
    /// - `&BTreeMap<String, serde_json::Value>` - Current live reactive application state.
    /// - `(f32, f32)` - Logical canvas dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<DynamicCanvas2dCommand>, String>` - Bounded draw command list or diagnostic.
    pub fn render_canvas_compiled(
        script: &CompiledScript,
        state: &BTreeMap<String, serde_json::Value>,
        canvas_size: (f32, f32),
    ) -> Result<Vec<DynamicCanvas2dCommand>, String> {
        let empty_event: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        let seed: u64 = state
            .get(SCRIPT_STATE_RNG_KEY)
            .and_then(|v: &serde_json::Value| v.as_u64())
            .filter(|n: &u64| *n != 0)
            .unwrap_or(SCRIPT_DEFAULT_RNG_SEED);
        let safe_w: f32 = if canvas_size.0 > 0.0 && canvas_size.0.is_finite() {
            canvas_size.0
        } else {
            SCRIPT_VM_DEFAULT_CANVAS_W
        };
        let safe_h: f32 = if canvas_size.1 > 0.0 && canvas_size.1.is_finite() {
            canvas_size.1
        } else {
            SCRIPT_VM_DEFAULT_CANVAS_H
        };
        let mut env: ScriptExecEnv<'_> = ScriptExecEnv {
            state: Cow::Borrowed(state),
            event: &empty_event,
            scopes: vec![BTreeMap::new()],
            canvas_size: (safe_w, safe_h),
            draw_commands: Vec::new(),
            toast_message: None,
            rng_state: seed,
            steps: 0,
            depth: 0,
        };
        let _: ScriptFlow = env.exec_block(&script.stmts)?;
        Ok(env.draw_commands)
    }

    /// Parses and executes a fuel-bounded sandboxed script against `state` and `event`, returning the updated state, optional return value, optional toast, and any emitted canvas draw commands.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    /// - `&BTreeMap<String, serde_json::Value>` - Initial reactive state map (`state.*`).
    /// - `&BTreeMap<String, serde_json::Value>` - Event payload map (`event.*`).
    /// - `(f32, f32)` - Logical canvas dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicScriptExecResult, String>` - Execution outcome or safety/syntax diagnostic.
    pub fn execute(
        code: &str,
        state: &BTreeMap<String, serde_json::Value>,
        event: &BTreeMap<String, serde_json::Value>,
        canvas_size: (f32, f32),
    ) -> Result<DynamicScriptExecResult, String> {
        let compiled: CompiledScript = Self::compile(code)?;
        Self::execute_compiled(&compiled, state, event, canvas_size)
    }

    /// Evaluates a read-only sandboxed draw script against live reactive `state`, returning bounded GPU 2D vector draw commands.
    ///
    /// # Arguments
    ///
    /// - `&str` - Draw script source invoking `clear`, `rect`, `circle`, `line`, and `text`.
    /// - `&BTreeMap<String, serde_json::Value>` - Current live reactive application state.
    /// - `(f32, f32)` - Logical canvas dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<DynamicCanvas2dCommand>, String>` - Bounded draw command list or diagnostic.
    pub fn render_canvas(
        draw_script: &str,
        state: &BTreeMap<String, serde_json::Value>,
        canvas_size: (f32, f32),
    ) -> Result<Vec<DynamicCanvas2dCommand>, String> {
        let compiled: CompiledScript = Self::compile(draw_script)?;
        Self::render_canvas_compiled(&compiled, state, canvas_size)
    }

    /// Validates that a sandboxed script parses cleanly within byte and nesting limits without executing side effects.
    ///
    /// # Arguments
    ///
    /// - `&str` - Script source text to validate.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when syntactically valid and within sandbox limits.
    pub fn validate_syntax(code: &str) -> Result<(), String> {
        let _: CompiledScript = Self::compile(code)?;
        Ok(())
    }
}

/// Recursive-descent parser for the sandboxed dynamic script language.
impl<'a> ScriptParser<'a> {
    /// Peeks the current token without advancing.
    ///
    /// # Returns
    ///
    /// - `Option<&'a ScriptToken>` - Current token or `None` at EOF.
    fn peek(&self) -> Option<&'a ScriptToken> {
        let Self { tokens, pos, .. } = self;
        tokens.get(*pos)
    }

    /// Peeks `offset` tokens ahead of the current cursor.
    ///
    /// # Arguments
    ///
    /// - `usize` - Lookahead offset.
    ///
    /// # Returns
    ///
    /// - `Option<&'a ScriptToken>` - Lookahead token or `None`.
    fn peek_at(&self, offset: usize) -> Option<&'a ScriptToken> {
        let Self { tokens, pos, .. } = self;
        tokens.get(*pos + offset)
    }

    /// Consumes and returns the current token.
    ///
    /// # Returns
    ///
    /// - `Option<&'a ScriptToken>` - Consumed token or `None`.
    fn advance(&mut self) -> Option<&'a ScriptToken> {
        let Self { tokens, pos, .. } = self;
        let tok: Option<&'a ScriptToken> = tokens.get(*pos);
        if tok.is_some() {
            *pos += 1;
        }
        tok
    }

    /// Consumes `expected` if present, otherwise returns a syntax error.
    ///
    /// # Arguments
    ///
    /// - `&ScriptToken` - Required token.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit on match or diagnostic.
    fn consume_token(&mut self, expected: &ScriptToken) -> Result<(), String> {
        match self.advance() {
            Some(tok) if tok == expected => Ok(()),
            other => Err(format!("expected `{expected:?}`, found `{other:?}`")),
        }
    }

    /// Consumes an optional trailing semicolon `;`.
    fn consume_optional_semi(&mut self) {
        if self.peek() == Some(&ScriptToken::Semi) {
            let _: Option<&'a ScriptToken> = self.advance();
        }
    }

    /// Increments nesting depth and fails if `SCRIPT_VM_MAX_DEPTH` is exceeded.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit when within depth limit.
    fn enter_depth(&mut self) -> Result<(), String> {
        let Self { depth, .. } = self;
        if *depth >= SCRIPT_VM_MAX_DEPTH {
            return Err(ERR_SCRIPT_DEPTH_LIMIT.to_string());
        }
        *depth += 1;
        Ok(())
    }

    /// Decrements nesting depth cleanly.
    fn leave_depth(&mut self) {
        let Self { depth, .. } = self;
        *depth = depth.saturating_sub(1);
    }

    /// Parses all top-level statements until EOF.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<ScriptStmt>, String>` - Parsed statement sequence.
    pub(crate) fn parse_program(&mut self) -> Result<Vec<ScriptStmt>, String> {
        let mut stmts: Vec<ScriptStmt> = Vec::new();
        while let Some(tok) = self.peek() {
            if *tok == ScriptToken::Semi {
                let _: Option<&'a ScriptToken> = self.advance();
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    /// Parses a `{ ... }` delimited block of statements.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<ScriptStmt>, String>` - Block statements.
    fn parse_block(&mut self) -> Result<Vec<ScriptStmt>, String> {
        self.enter_depth()?;
        self.consume_token(&ScriptToken::LBrace)?;
        let mut stmts: Vec<ScriptStmt> = Vec::new();
        while let Some(tok) = self.peek() {
            if *tok == ScriptToken::RBrace {
                let _: Option<&'a ScriptToken> = self.advance();
                self.leave_depth();
                return Ok(stmts);
            }
            if *tok == ScriptToken::Semi {
                let _: Option<&'a ScriptToken> = self.advance();
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        self.leave_depth();
        Err(ERR_SCRIPT_UNEXPECTED_EOF.to_string())
    }

    /// Parses one statement.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptStmt, String>` - Parsed statement node.
    fn parse_stmt(&mut self) -> Result<ScriptStmt, String> {
        if let Some(ScriptToken::Ident(word)) = self.peek() {
            match word.as_str() {
                KW_LET => return self.parse_let_stmt(),
                KW_IF => return self.parse_if_stmt(),
                KW_WHILE => return self.parse_while_stmt(),
                KW_FOR => return self.parse_for_stmt(),
                KW_BREAK => {
                    let _: Option<&'a ScriptToken> = self.advance();
                    self.consume_optional_semi();
                    return Ok(ScriptStmt::Break);
                }
                KW_CONTINUE => {
                    let _: Option<&'a ScriptToken> = self.advance();
                    self.consume_optional_semi();
                    return Ok(ScriptStmt::Continue);
                }
                KW_RETURN => {
                    let _: Option<&'a ScriptToken> = self.advance();
                    let val: Option<ScriptExpr> = match self.peek() {
                        None | Some(ScriptToken::Semi) | Some(ScriptToken::RBrace) => None,
                        _ => Some(self.parse_expr()?),
                    };
                    self.consume_optional_semi();
                    return Ok(ScriptStmt::Return(val));
                }
                _ => {}
            }
        }
        let expr: ScriptExpr = self.parse_expr()?;
        let assign_op: Option<ScriptAssignOp> = match self.peek() {
            Some(ScriptToken::Assign) => Some(ScriptAssignOp::Set),
            Some(ScriptToken::PlusAssign) => Some(ScriptAssignOp::Add),
            Some(ScriptToken::MinusAssign) => Some(ScriptAssignOp::Sub),
            Some(ScriptToken::StarAssign) => Some(ScriptAssignOp::Mul),
            Some(ScriptToken::SlashAssign) => Some(ScriptAssignOp::Div),
            _ => None,
        };
        if let Some(op) = assign_op {
            let _: Option<&'a ScriptToken> = self.advance();
            let rhs: ScriptExpr = self.parse_expr()?;
            self.consume_optional_semi();
            let (root, path): (String, Vec<ScriptPathSeg>) = Self::extract_lvalue(expr)?;
            return Ok(ScriptStmt::Assign {
                root,
                path,
                op,
                value: rhs,
            });
        }
        self.consume_optional_semi();
        Ok(ScriptStmt::Expr(expr))
    }

    /// Converts an assignment left-hand expression (`x`, `state.score`, `state.grid[i].v`) into `(root, path)`.
    ///
    /// # Arguments
    ///
    /// - `ScriptExpr` - Parsed left-hand expression.
    ///
    /// # Returns
    ///
    /// - `Result<(String, Vec<ScriptPathSeg>), String>` - Root identifier and nested path segments.
    fn extract_lvalue(expr: ScriptExpr) -> Result<(String, Vec<ScriptPathSeg>), String> {
        let mut rev_segs: Vec<ScriptPathSeg> = Vec::new();
        let mut cur: ScriptExpr = expr;
        loop {
            match cur {
                ScriptExpr::Ident(root) => {
                    rev_segs.reverse();
                    return Ok((root, rev_segs));
                }
                ScriptExpr::Field { target, field } => {
                    rev_segs.push(ScriptPathSeg::Field(field));
                    cur = *target;
                }
                ScriptExpr::Index { target, index } => {
                    rev_segs.push(ScriptPathSeg::Index(*index));
                    cur = *target;
                }
                _ => return Err("invalid assignment target in script".to_string()),
            }
        }
    }

    /// Parses `let ident = expr;`.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptStmt, String>` - Local binding statement.
    fn parse_let_stmt(&mut self) -> Result<ScriptStmt, String> {
        let _: Option<&'a ScriptToken> = self.advance();
        let name: String = match self.advance() {
            Some(ScriptToken::Ident(n)) => n.clone(),
            other => {
                return Err(format!(
                    "expected identifier after `let`, found `{other:?}`"
                ));
            }
        };
        self.consume_token(&ScriptToken::Assign)?;
        let value: ScriptExpr = self.parse_expr()?;
        self.consume_optional_semi();
        Ok(ScriptStmt::Let { name, value })
    }

    /// Parses `if cond { ... } else ...`.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptStmt, String>` - Conditional statement.
    fn parse_if_stmt(&mut self) -> Result<ScriptStmt, String> {
        let _: Option<&'a ScriptToken> = self.advance();
        let cond: ScriptExpr = if self.peek() == Some(&ScriptToken::LParen) {
            let _: Option<&'a ScriptToken> = self.advance();
            let inner: ScriptExpr = self.parse_expr()?;
            self.consume_token(&ScriptToken::RParen)?;
            inner
        } else {
            self.parse_expr()?
        };
        let then_body: Vec<ScriptStmt> = self.parse_block()?;
        let else_body: Vec<ScriptStmt> = if matches!(self.peek(), Some(ScriptToken::Ident(w)) if w == KW_ELSE)
        {
            let _: Option<&'a ScriptToken> = self.advance();
            if matches!(self.peek(), Some(ScriptToken::Ident(w)) if w == KW_IF) {
                vec![self.parse_if_stmt()?]
            } else {
                self.parse_block()?
            }
        } else {
            Vec::new()
        };
        Ok(ScriptStmt::If {
            cond,
            then_body,
            else_body,
        })
    }

    /// Parses `while cond { ... }`.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptStmt, String>` - While loop statement.
    fn parse_while_stmt(&mut self) -> Result<ScriptStmt, String> {
        let _: Option<&'a ScriptToken> = self.advance();
        let cond: ScriptExpr = if self.peek() == Some(&ScriptToken::LParen) {
            let _: Option<&'a ScriptToken> = self.advance();
            let inner: ScriptExpr = self.parse_expr()?;
            self.consume_token(&ScriptToken::RParen)?;
            inner
        } else {
            self.parse_expr()?
        };
        let body: Vec<ScriptStmt> = self.parse_block()?;
        Ok(ScriptStmt::While { cond, body })
    }

    /// Parses `for var in start..end { ... }` or `for var in iterable { ... }`.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptStmt, String>` - For loop statement.
    fn parse_for_stmt(&mut self) -> Result<ScriptStmt, String> {
        let _: Option<&'a ScriptToken> = self.advance();
        let has_paren: bool = self.peek() == Some(&ScriptToken::LParen);
        if has_paren {
            let _: Option<&'a ScriptToken> = self.advance();
        }
        let var: String = match self.advance() {
            Some(ScriptToken::Ident(n)) => n.clone(),
            other => return Err(format!("expected loop variable, found `{other:?}`")),
        };
        match self.advance() {
            Some(ScriptToken::Ident(w)) if w == KW_IN => {}
            other => return Err(format!("expected `in` in for loop, found `{other:?}`")),
        }
        let first_expr: ScriptExpr = self.parse_expr()?;
        if self.peek() == Some(&ScriptToken::DotDot) {
            let _: Option<&'a ScriptToken> = self.advance();
            let end_expr: ScriptExpr = self.parse_expr()?;
            if has_paren {
                self.consume_token(&ScriptToken::RParen)?;
            }
            let body: Vec<ScriptStmt> = self.parse_block()?;
            return Ok(ScriptStmt::ForRange {
                var,
                start: first_expr,
                end: end_expr,
                body,
            });
        }
        if has_paren {
            self.consume_token(&ScriptToken::RParen)?;
        }
        let body: Vec<ScriptStmt> = self.parse_block()?;
        Ok(ScriptStmt::ForIn {
            var,
            iterable: first_expr,
            body,
        })
    }

    /// Parses a full precedence-ordered expression.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_expr(&mut self) -> Result<ScriptExpr, String> {
        self.enter_depth()?;
        let res: Result<ScriptExpr, String> = self.parse_or();
        self.leave_depth();
        res
    }

    /// Parses logical OR (`||`) expressions.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_or(&mut self) -> Result<ScriptExpr, String> {
        let mut left: ScriptExpr = self.parse_and()?;
        while self.peek() == Some(&ScriptToken::Or) {
            let _: Option<&'a ScriptToken> = self.advance();
            let right: ScriptExpr = self.parse_and()?;
            left = ScriptExpr::Binary {
                op: ScriptBinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses logical AND (`&&`) expressions.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_and(&mut self) -> Result<ScriptExpr, String> {
        let mut left: ScriptExpr = self.parse_equality()?;
        while self.peek() == Some(&ScriptToken::And) {
            let _: Option<&'a ScriptToken> = self.advance();
            let right: ScriptExpr = self.parse_equality()?;
            left = ScriptExpr::Binary {
                op: ScriptBinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses equality (`==`, `!=`) expressions.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_equality(&mut self) -> Result<ScriptExpr, String> {
        let mut left: ScriptExpr = self.parse_comparison()?;
        while let Some(tok) = self.peek() {
            let op: ScriptBinOp = match tok {
                ScriptToken::Eq => ScriptBinOp::Eq,
                ScriptToken::Ne => ScriptBinOp::Ne,
                _ => break,
            };
            let _: Option<&'a ScriptToken> = self.advance();
            let right: ScriptExpr = self.parse_comparison()?;
            left = ScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses comparison (`<`, `<=`, `>`, `>=`) expressions.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_comparison(&mut self) -> Result<ScriptExpr, String> {
        let mut left: ScriptExpr = self.parse_additive()?;
        while let Some(tok) = self.peek() {
            let op: ScriptBinOp = match tok {
                ScriptToken::Lt => ScriptBinOp::Lt,
                ScriptToken::Le => ScriptBinOp::Le,
                ScriptToken::Gt => ScriptBinOp::Gt,
                ScriptToken::Ge => ScriptBinOp::Ge,
                _ => break,
            };
            let _: Option<&'a ScriptToken> = self.advance();
            let right: ScriptExpr = self.parse_additive()?;
            left = ScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses additive (`+`, `-`) expressions.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_additive(&mut self) -> Result<ScriptExpr, String> {
        let mut left: ScriptExpr = self.parse_multiplicative()?;
        while let Some(tok) = self.peek() {
            let op: ScriptBinOp = match tok {
                ScriptToken::Plus => ScriptBinOp::Add,
                ScriptToken::Minus => ScriptBinOp::Sub,
                _ => break,
            };
            let _: Option<&'a ScriptToken> = self.advance();
            let right: ScriptExpr = self.parse_multiplicative()?;
            left = ScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses multiplicative (`*`, `/`, `%`) expressions.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_multiplicative(&mut self) -> Result<ScriptExpr, String> {
        let mut left: ScriptExpr = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            let op: ScriptBinOp = match tok {
                ScriptToken::Star => ScriptBinOp::Mul,
                ScriptToken::Slash => ScriptBinOp::Div,
                ScriptToken::Percent => ScriptBinOp::Rem,
                _ => break,
            };
            let _: Option<&'a ScriptToken> = self.advance();
            let right: ScriptExpr = self.parse_unary()?;
            left = ScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses prefix unary (`-`, `!`) expressions.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_unary(&mut self) -> Result<ScriptExpr, String> {
        match self.peek() {
            Some(ScriptToken::Minus) => {
                let _: Option<&'a ScriptToken> = self.advance();
                let expr: ScriptExpr = self.parse_unary()?;
                Ok(ScriptExpr::Unary {
                    op: ScriptUnaryOp::Neg,
                    expr: Box::new(expr),
                })
            }
            Some(ScriptToken::Not) => {
                let _: Option<&'a ScriptToken> = self.advance();
                let expr: ScriptExpr = self.parse_unary()?;
                Ok(ScriptExpr::Unary {
                    op: ScriptUnaryOp::Not,
                    expr: Box::new(expr),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    /// Parses postfix property access (`.field`) and indexing (`[idx]`).
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_postfix(&mut self) -> Result<ScriptExpr, String> {
        let mut base: ScriptExpr = self.parse_primary()?;
        loop {
            match self.peek() {
                Some(ScriptToken::Dot) => {
                    let _: Option<&'a ScriptToken> = self.advance();
                    let field: String = match self.advance() {
                        Some(ScriptToken::Ident(f)) => f.clone(),
                        other => {
                            return Err(format!("expected property after `.`, found `{other:?}`"));
                        }
                    };
                    base = ScriptExpr::Field {
                        target: Box::new(base),
                        field,
                    };
                }
                Some(ScriptToken::LBracket) => {
                    let _: Option<&'a ScriptToken> = self.advance();
                    let index: ScriptExpr = self.parse_expr()?;
                    self.consume_token(&ScriptToken::RBracket)?;
                    base = ScriptExpr::Index {
                        target: Box::new(base),
                        index: Box::new(index),
                    };
                }
                _ => break,
            }
        }
        Ok(base)
    }

    /// Parses a primary literal, identifier, call, parenthesized expression, array, or object.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptExpr, String>` - Expression AST node.
    fn parse_primary(&mut self) -> Result<ScriptExpr, String> {
        let Some(tok) = self.advance() else {
            return Err(ERR_SCRIPT_UNEXPECTED_EOF.to_string());
        };
        match tok {
            ScriptToken::Number(n) => Ok(ScriptExpr::Literal(script_num_to_val(*n))),
            ScriptToken::String(s) => Ok(ScriptExpr::Literal(serde_json::Value::String(s.clone()))),
            ScriptToken::Bool(b) => Ok(ScriptExpr::Literal(serde_json::Value::Bool(*b))),
            ScriptToken::Null => Ok(ScriptExpr::Literal(serde_json::Value::Null)),
            ScriptToken::Ident(name) => {
                if self.peek() == Some(&ScriptToken::LParen) {
                    let _: Option<&'a ScriptToken> = self.advance();
                    let args: Vec<ScriptExpr> = self.parse_arg_list(&ScriptToken::RParen)?;
                    Ok(ScriptExpr::Call {
                        name: name.clone(),
                        args,
                    })
                } else {
                    Ok(ScriptExpr::Ident(name.clone()))
                }
            }
            ScriptToken::LParen => {
                let inner: ScriptExpr = self.parse_expr()?;
                self.consume_token(&ScriptToken::RParen)?;
                Ok(inner)
            }
            ScriptToken::LBracket => {
                let items: Vec<ScriptExpr> = self.parse_arg_list(&ScriptToken::RBracket)?;
                Ok(ScriptExpr::Array(items))
            }
            ScriptToken::LBrace => {
                let mut pairs: Vec<(String, ScriptExpr)> = Vec::new();
                while let Some(next_tok) = self.peek() {
                    if *next_tok == ScriptToken::RBrace {
                        let _: Option<&'a ScriptToken> = self.advance();
                        return Ok(ScriptExpr::Object(pairs));
                    }
                    let key: String = match self.advance() {
                        Some(ScriptToken::Ident(k)) | Some(ScriptToken::String(k)) => k.clone(),
                        other => return Err(format!("expected object key, found `{other:?}`")),
                    };
                    self.consume_token(&ScriptToken::Colon)?;
                    let val: ScriptExpr = self.parse_expr()?;
                    pairs.push((key, val));
                    if self.peek() == Some(&ScriptToken::Comma) {
                        let _: Option<&'a ScriptToken> = self.advance();
                    } else if self.peek() == Some(&ScriptToken::RBrace) {
                        let _: Option<&'a ScriptToken> = self.advance();
                        return Ok(ScriptExpr::Object(pairs));
                    } else {
                        return Err("expected `,` or `}` in script object".to_string());
                    }
                }
                Err(ERR_SCRIPT_UNEXPECTED_EOF.to_string())
            }
            other => Err(format!("unexpected token `{other:?}` in script")),
        }
    }

    /// Parses a comma-separated expression list ending with `closing`.
    ///
    /// # Arguments
    ///
    /// - `&ScriptToken` - Closing delimiter token (`RParen` or `RBracket`).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<ScriptExpr>, String>` - Parsed list items.
    fn parse_arg_list(&mut self, closing: &ScriptToken) -> Result<Vec<ScriptExpr>, String> {
        let mut items: Vec<ScriptExpr> = Vec::new();
        while let Some(tok) = self.peek() {
            if tok == closing {
                let _: Option<&'a ScriptToken> = self.advance();
                return Ok(items);
            }
            items.push(self.parse_expr()?);
            if self.peek() == Some(&ScriptToken::Comma) {
                let _: Option<&'a ScriptToken> = self.advance();
                if self.peek() == Some(closing) {
                    let _: Option<&'a ScriptToken> = self.advance();
                    return Ok(items);
                }
            } else if self.peek() == Some(closing) {
                let _: Option<&'a ScriptToken> = self.advance();
                return Ok(items);
            } else {
                let next_hint: Option<&'a ScriptToken> = self.peek_at(0);
                return Err(format!(
                    "expected `,` or `{closing:?}`, found `{next_hint:?}`"
                ));
            }
        }
        Err(ERR_SCRIPT_UNEXPECTED_EOF.to_string())
    }
}

/// Fuel-bounded sandboxed interpreter methods for [`ScriptExecEnv`].
impl ScriptExecEnv<'_> {
    /// Charges one fuel unit and aborts with `ERR_SCRIPT_STEP_LIMIT` when exceeded.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit when fuel remains.
    fn tick_fuel(&mut self) -> Result<(), String> {
        let Self { steps, .. } = self;
        *steps = steps.saturating_add(1);
        if *steps > SCRIPT_VM_MAX_STEPS {
            return Err(ERR_SCRIPT_STEP_LIMIT.to_string());
        }
        Ok(())
    }

    /// Advances the deterministic Xorshift64* PRNG and returns a `u64`.
    ///
    /// # Returns
    ///
    /// - `u64` - Next pseudo-random word.
    fn next_rand_u64(&mut self) -> u64 {
        let Self { rng_state, .. } = self;
        let mut x: u64 = if *rng_state == 0 {
            SCRIPT_DEFAULT_RNG_SEED
        } else {
            *rng_state
        };
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        *rng_state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Executes a block of statements in a fresh lexical scope.
    ///
    /// # Arguments
    ///
    /// - `&[ScriptStmt]` - Statements to execute.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptFlow, String>` - Propagated control flow or runtime error.
    pub(crate) fn exec_block(&mut self, stmts: &[ScriptStmt]) -> Result<ScriptFlow, String> {
        {
            let Self { depth, scopes, .. } = self;
            if *depth >= SCRIPT_VM_MAX_DEPTH {
                return Err(ERR_SCRIPT_DEPTH_LIMIT.to_string());
            }
            *depth += 1;
            scopes.push(BTreeMap::new());
        }
        let mut outcome: Result<ScriptFlow, String> = Ok(ScriptFlow::Next);
        for stmt in stmts.iter() {
            match self.exec_stmt(stmt) {
                Ok(ScriptFlow::Next) => {}
                other => {
                    outcome = other;
                    break;
                }
            }
        }
        {
            let Self { depth, scopes, .. } = self;
            let _: Option<BTreeMap<String, serde_json::Value>> = scopes.pop();
            *depth = depth.saturating_sub(1);
        }
        outcome
    }

    /// Executes one statement node.
    ///
    /// # Arguments
    ///
    /// - `&ScriptStmt` - Statement to run.
    ///
    /// # Returns
    ///
    /// - `Result<ScriptFlow, String>` - Control-flow outcome or error.
    fn exec_stmt(&mut self, stmt: &ScriptStmt) -> Result<ScriptFlow, String> {
        self.tick_fuel()?;
        match stmt {
            ScriptStmt::Let { name, value } => {
                let val: serde_json::Value = self.eval_expr(value)?;
                let Self { scopes, .. } = self;
                if let Some(frame) = scopes.last_mut() {
                    let _: Option<serde_json::Value> = frame.insert(name.clone(), val);
                }
                Ok(ScriptFlow::Next)
            }
            ScriptStmt::Assign {
                root,
                path,
                op,
                value,
            } => {
                let mut eval_segs: Vec<serde_json::Value> = Vec::with_capacity(path.len());
                for seg in path.iter() {
                    match seg {
                        ScriptPathSeg::Field(f) => {
                            eval_segs.push(serde_json::Value::String(f.clone()));
                        }
                        ScriptPathSeg::Index(idx_expr) => {
                            eval_segs.push(self.eval_expr(idx_expr)?);
                        }
                    }
                }
                let rhs: serde_json::Value = self.eval_expr(value)?;
                self.assign_path(root, &eval_segs, *op, rhs)?;
                Ok(ScriptFlow::Next)
            }
            ScriptStmt::Expr(expr) => {
                let _: serde_json::Value = self.eval_expr(expr)?;
                Ok(ScriptFlow::Next)
            }
            ScriptStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond_val: serde_json::Value = self.eval_expr(cond)?;
                if script_val_is_truthy(&cond_val) {
                    self.exec_block(then_body)
                } else if !else_body.is_empty() {
                    self.exec_block(else_body)
                } else {
                    Ok(ScriptFlow::Next)
                }
            }
            ScriptStmt::While { cond, body } => {
                loop {
                    self.tick_fuel()?;
                    let cond_val: serde_json::Value = self.eval_expr(cond)?;
                    if !script_val_is_truthy(&cond_val) {
                        break;
                    }
                    match self.exec_block(body)? {
                        ScriptFlow::Next | ScriptFlow::Continue => {}
                        ScriptFlow::Break => break,
                        ScriptFlow::Return(val) => return Ok(ScriptFlow::Return(val)),
                    }
                }
                Ok(ScriptFlow::Next)
            }
            ScriptStmt::ForRange {
                var,
                start,
                end,
                body,
            } => {
                let s_val: i64 = script_val_as_f64(&self.eval_expr(start)?) as i64;
                let e_val: i64 = script_val_as_f64(&self.eval_expr(end)?) as i64;
                let capped_end: i64 = e_val.min(s_val.saturating_add(SCRIPT_VM_MAX_RANGE_SPAN));
                let mut cur: i64 = s_val;
                while cur < capped_end {
                    self.tick_fuel()?;
                    {
                        let Self { scopes, .. } = self;
                        let mut loop_frame: BTreeMap<String, serde_json::Value> = BTreeMap::new();
                        let _: Option<serde_json::Value> =
                            loop_frame.insert(var.clone(), serde_json::Value::from(cur));
                        scopes.push(loop_frame);
                    }
                    let flow: Result<ScriptFlow, String> = self.exec_block(body);
                    {
                        let Self { scopes, .. } = self;
                        let _: Option<BTreeMap<String, serde_json::Value>> = scopes.pop();
                    }
                    match flow? {
                        ScriptFlow::Next | ScriptFlow::Continue => {}
                        ScriptFlow::Break => break,
                        ScriptFlow::Return(val) => return Ok(ScriptFlow::Return(val)),
                    }
                    cur += 1;
                }
                Ok(ScriptFlow::Next)
            }
            ScriptStmt::ForIn {
                var,
                iterable,
                body,
            } => {
                let iter_val: serde_json::Value = self.eval_expr(iterable)?;
                let items: Vec<serde_json::Value> = match iter_val {
                    serde_json::Value::Array(arr) => arr,
                    _ => Vec::new(),
                };
                for item in items.into_iter().take(SCRIPT_VM_MAX_COLLECTION_LEN) {
                    self.tick_fuel()?;
                    {
                        let Self { scopes, .. } = self;
                        let mut loop_frame: BTreeMap<String, serde_json::Value> = BTreeMap::new();
                        let _: Option<serde_json::Value> = loop_frame.insert(var.clone(), item);
                        scopes.push(loop_frame);
                    }
                    let flow: Result<ScriptFlow, String> = self.exec_block(body);
                    {
                        let Self { scopes, .. } = self;
                        let _: Option<BTreeMap<String, serde_json::Value>> = scopes.pop();
                    }
                    match flow? {
                        ScriptFlow::Next | ScriptFlow::Continue => {}
                        ScriptFlow::Break => break,
                        ScriptFlow::Return(val) => return Ok(ScriptFlow::Return(val)),
                    }
                }
                Ok(ScriptFlow::Next)
            }
            ScriptStmt::Break => Ok(ScriptFlow::Break),
            ScriptStmt::Continue => Ok(ScriptFlow::Continue),
            ScriptStmt::Return(expr_opt) => {
                let val: serde_json::Value = match expr_opt {
                    Some(expr) => self.eval_expr(expr)?,
                    None => serde_json::Value::Null,
                };
                Ok(ScriptFlow::Return(val))
            }
        }
    }

    /// Assigns `rhs` to `root[segs...]` inside reactive `state` or active lexical scopes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Root identifier (`state` or local variable).
    /// - `&[serde_json::Value]` - Evaluated path segments.
    /// - `ScriptAssignOp` - Assignment operator.
    /// - `serde_json::Value` - Evaluated right-hand operand.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit on success or sandbox error.
    fn assign_path(
        &mut self,
        root: &str,
        segs: &[serde_json::Value],
        op: ScriptAssignOp,
        rhs: serde_json::Value,
    ) -> Result<(), String> {
        if root == SCRIPT_IDENT_STATE {
            let Some((first, rest)) = segs.split_first() else {
                return Ok(());
            };
            let key: String = script_val_to_string(first);
            let Self { state, .. } = self;
            let state_map: &mut BTreeMap<String, serde_json::Value> = state.to_mut();
            if !state_map.contains_key(&key) && state_map.len() >= SCRIPT_VM_MAX_COLLECTION_LEN {
                return Err(ERR_SCRIPT_COLLECTION_LIMIT.to_string());
            }
            let entry: &mut serde_json::Value =
                state_map.entry(key).or_insert(serde_json::Value::Null);
            return mutate_script_nested_value(entry, rest, op, rhs);
        }
        let Self { scopes, .. } = self;
        for frame in scopes.iter_mut().rev() {
            if let Some(slot) = frame.get_mut(root) {
                return mutate_script_nested_value(slot, segs, op, rhs);
            }
        }
        if let Some(frame) = scopes.last_mut() {
            let mut slot: serde_json::Value = serde_json::Value::Null;
            mutate_script_nested_value(&mut slot, segs, op, rhs)?;
            let _: Option<serde_json::Value> = frame.insert(root.to_string(), slot);
        }
        Ok(())
    }

    /// Resolves a variable identifier from lexical scopes, `state`, `event`, or canvas dimensions.
    ///
    /// # Arguments
    ///
    /// - `&str` - Variable name.
    ///
    /// # Returns
    ///
    /// - `serde_json::Value` - Resolved value or `Null`.
    fn lookup_ident(&self, name: &str) -> serde_json::Value {
        let Self {
            state,
            event,
            scopes,
            canvas_size,
            ..
        } = self;
        for frame in scopes.iter().rev() {
            if let Some(val) = frame.get(name) {
                return val.clone();
            }
        }
        match name {
            SCRIPT_IDENT_STATE => script_btree_to_obj(state),
            SCRIPT_IDENT_EVENT => script_btree_to_obj(event),
            SCRIPT_IDENT_WIDTH => script_num_to_val(canvas_size.0 as f64),
            SCRIPT_IDENT_HEIGHT => script_num_to_val(canvas_size.1 as f64),
            _ => state
                .get(name)
                .or_else(|| event.get(name))
                .cloned()
                .unwrap_or(serde_json::Value::Null),
        }
    }

    /// Evaluates one expression AST node.
    ///
    /// # Arguments
    ///
    /// - `&ScriptExpr` - Expression to evaluate.
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Evaluated value or runtime error.
    fn eval_expr(&mut self, expr: &ScriptExpr) -> Result<serde_json::Value, String> {
        self.tick_fuel()?;
        match expr {
            ScriptExpr::Literal(val) => Ok(val.clone()),
            ScriptExpr::Ident(name) => Ok(self.lookup_ident(name)),
            ScriptExpr::Array(items) => {
                if items.len() > SCRIPT_VM_MAX_COLLECTION_LEN {
                    return Err(ERR_SCRIPT_COLLECTION_LIMIT.to_string());
                }
                let mut out: Vec<serde_json::Value> = Vec::with_capacity(items.len());
                for item in items.iter() {
                    out.push(self.eval_expr(item)?);
                }
                Ok(serde_json::Value::Array(out))
            }
            ScriptExpr::Object(pairs) => {
                if pairs.len() > SCRIPT_VM_MAX_COLLECTION_LEN {
                    return Err(ERR_SCRIPT_COLLECTION_LIMIT.to_string());
                }
                let mut map: Map<String, serde_json::Value> = Map::with_capacity(pairs.len());
                for (k, v_expr) in pairs.iter() {
                    let val: serde_json::Value = self.eval_expr(v_expr)?;
                    let _: Option<serde_json::Value> = map.insert(k.clone(), val);
                }
                Ok(serde_json::Value::Object(map))
            }
            ScriptExpr::Field { target, field } => {
                if let ScriptExpr::Ident(root_ident) = target.as_ref() {
                    let Self {
                        scopes,
                        state,
                        event,
                        ..
                    } = self;
                    let shadowed: bool =
                        scopes
                            .iter()
                            .any(|frame: &BTreeMap<String, serde_json::Value>| {
                                frame.contains_key(root_ident)
                            });
                    if !shadowed && root_ident == SCRIPT_IDENT_STATE {
                        return Ok(state.get(field).cloned().unwrap_or(serde_json::Value::Null));
                    }
                    if !shadowed && root_ident == SCRIPT_IDENT_EVENT {
                        return Ok(event.get(field).cloned().unwrap_or(serde_json::Value::Null));
                    }
                }
                let base: serde_json::Value = self.eval_expr(target)?;
                match base {
                    serde_json::Value::Object(map) => {
                        Ok(map.get(field).cloned().unwrap_or(serde_json::Value::Null))
                    }
                    serde_json::Value::Array(arr) if field == FN_LEN => {
                        Ok(serde_json::Value::from(arr.len() as u64))
                    }
                    serde_json::Value::String(s) if field == FN_LEN => {
                        Ok(serde_json::Value::from(s.chars().count() as u64))
                    }
                    _ => Ok(serde_json::Value::Null),
                }
            }
            ScriptExpr::Index { target, index } => {
                if let ScriptExpr::Ident(root_ident) = target.as_ref() {
                    let shadowed: bool = {
                        let Self { scopes, .. } = self;
                        scopes
                            .iter()
                            .any(|frame: &BTreeMap<String, serde_json::Value>| {
                                frame.contains_key(root_ident)
                            })
                    };
                    if !shadowed
                        && (root_ident == SCRIPT_IDENT_STATE || root_ident == SCRIPT_IDENT_EVENT)
                    {
                        let idx_val: serde_json::Value = self.eval_expr(index)?;
                        let key: String = script_val_to_string(&idx_val);
                        let Self { state, event, .. } = self;
                        let looked: Option<&serde_json::Value> = if root_ident == SCRIPT_IDENT_STATE
                        {
                            state.get(&key)
                        } else {
                            event.get(&key)
                        };
                        return Ok(looked.cloned().unwrap_or(serde_json::Value::Null));
                    }
                }
                let base: serde_json::Value = self.eval_expr(target)?;
                let idx_val: serde_json::Value = self.eval_expr(index)?;
                match (base, idx_val) {
                    (serde_json::Value::Array(arr), idx_v) => {
                        let raw_i: i64 = script_val_as_f64(&idx_v) as i64;
                        if raw_i < 0 {
                            Ok(serde_json::Value::Null)
                        } else {
                            Ok(arr
                                .get(raw_i as usize)
                                .cloned()
                                .unwrap_or(serde_json::Value::Null))
                        }
                    }
                    (serde_json::Value::Object(map), key_v) => {
                        let key: String = script_val_to_string(&key_v);
                        Ok(map.get(&key).cloned().unwrap_or(serde_json::Value::Null))
                    }
                    _ => Ok(serde_json::Value::Null),
                }
            }
            ScriptExpr::Unary { op, expr: inner } => {
                let val: serde_json::Value = self.eval_expr(inner)?;
                match op {
                    ScriptUnaryOp::Neg => Ok(script_num_to_val(-script_val_as_f64(&val))),
                    ScriptUnaryOp::Not => Ok(serde_json::Value::Bool(!script_val_is_truthy(&val))),
                }
            }
            ScriptExpr::Binary { op, left, right } => {
                if *op == ScriptBinOp::And {
                    let lhs: serde_json::Value = self.eval_expr(left)?;
                    if !script_val_is_truthy(&lhs) {
                        return Ok(serde_json::Value::Bool(false));
                    }
                    let rhs: serde_json::Value = self.eval_expr(right)?;
                    return Ok(serde_json::Value::Bool(script_val_is_truthy(&rhs)));
                }
                if *op == ScriptBinOp::Or {
                    let lhs: serde_json::Value = self.eval_expr(left)?;
                    if script_val_is_truthy(&lhs) {
                        return Ok(serde_json::Value::Bool(true));
                    }
                    let rhs: serde_json::Value = self.eval_expr(right)?;
                    return Ok(serde_json::Value::Bool(script_val_is_truthy(&rhs)));
                }
                let lhs: serde_json::Value = self.eval_expr(left)?;
                let rhs: serde_json::Value = self.eval_expr(right)?;
                eval_script_binary_op(*op, lhs, rhs)
            }
            ScriptExpr::Call { name, args } => self.eval_builtin_call(name, args),
        }
    }

    /// Executes a builtin math/collection helper or native 2D canvas draw primitive.
    ///
    /// # Arguments
    ///
    /// - `&str` - Function identifier.
    /// - `&[ScriptExpr]` - Raw argument expressions.
    ///
    /// # Returns
    ///
    /// - `Result<serde_json::Value, String>` - Return value or diagnostic.
    fn eval_builtin_call(
        &mut self,
        name: &str,
        args: &[ScriptExpr],
    ) -> Result<serde_json::Value, String> {
        let mut vals: Vec<serde_json::Value> = Vec::with_capacity(args.len());
        for arg in args.iter() {
            vals.push(self.eval_expr(arg)?);
        }
        let num_at: &dyn Fn(usize, f64) -> f64 = &|idx: usize, fallback: f64| -> f64 {
            vals.get(idx).map(script_val_as_f64).unwrap_or(fallback)
        };
        let str_at: &dyn Fn(usize) -> String =
            &|idx: usize| -> String { vals.get(idx).map(script_val_to_string).unwrap_or_default() };
        match name {
            FN_LEN => {
                let count: usize = match vals.first() {
                    Some(serde_json::Value::Array(a)) => a.len(),
                    Some(serde_json::Value::Object(m)) => m.len(),
                    Some(serde_json::Value::String(s)) => s.chars().count(),
                    _ => 0,
                };
                Ok(serde_json::Value::from(count as u64))
            }
            FN_PUSH => {
                let mut iter: vec::IntoIter<serde_json::Value> = vals.into_iter();
                let mut arr: Vec<serde_json::Value> = match iter.next() {
                    Some(serde_json::Value::Array(a)) => a,
                    _ => Vec::new(),
                };
                if arr.len() >= SCRIPT_VM_MAX_COLLECTION_LEN {
                    return Err(ERR_SCRIPT_COLLECTION_LIMIT.to_string());
                }
                let item: serde_json::Value = iter.next().unwrap_or(serde_json::Value::Null);
                arr.push(item);
                Ok(serde_json::Value::Array(arr))
            }
            FN_POP => {
                let mut arr: Vec<serde_json::Value> = match vals.into_iter().next() {
                    Some(serde_json::Value::Array(a)) => a,
                    _ => Vec::new(),
                };
                let _: Option<serde_json::Value> = arr.pop();
                Ok(serde_json::Value::Array(arr))
            }
            FN_REMOVE => {
                let idx: i64 = num_at(1, -1.0) as i64;
                let mut arr: Vec<serde_json::Value> = match vals.into_iter().next() {
                    Some(serde_json::Value::Array(a)) => a,
                    _ => Vec::new(),
                };
                if idx >= 0 && (idx as usize) < arr.len() {
                    let _: serde_json::Value = arr.remove(idx as usize);
                }
                Ok(serde_json::Value::Array(arr))
            }
            FN_SLICE => {
                let start: usize = (num_at(1, 0.0) as i64).max(0) as usize;
                let end_raw: i64 = num_at(2, SCRIPT_VM_MAX_COLLECTION_LEN as f64) as i64;
                let end: usize = end_raw.max(0) as usize;
                match vals.first() {
                    Some(serde_json::Value::Array(a)) => {
                        let s: usize = start.min(a.len());
                        let e: usize = end.min(a.len()).max(s);
                        Ok(serde_json::Value::Array(a[s..e].to_vec()))
                    }
                    Some(serde_json::Value::String(text)) => {
                        let chars: Vec<char> = text.chars().collect();
                        let s: usize = start.min(chars.len());
                        let e: usize = end.min(chars.len()).max(s);
                        let sub: String = chars[s..e].iter().collect();
                        Ok(serde_json::Value::String(sub))
                    }
                    _ => Ok(serde_json::Value::Array(Vec::new())),
                }
            }
            FN_ABS => Ok(script_num_to_val(num_at(0, 0.0).abs())),
            FN_MIN => Ok(script_num_to_val(num_at(0, 0.0).min(num_at(1, 0.0)))),
            FN_MAX => Ok(script_num_to_val(num_at(0, 0.0).max(num_at(1, 0.0)))),
            FN_CLAMP => {
                let v: f64 = num_at(0, 0.0);
                let lo: f64 = num_at(1, 0.0);
                let hi: f64 = num_at(2, lo);
                let safe_hi: f64 = hi.max(lo);
                Ok(script_num_to_val(v.clamp(lo, safe_hi)))
            }
            FN_FLOOR => Ok(script_num_to_val(num_at(0, 0.0).floor())),
            FN_CEIL => Ok(script_num_to_val(num_at(0, 0.0).ceil())),
            FN_ROUND => Ok(script_num_to_val(num_at(0, 0.0).round())),
            FN_SQRT => Ok(script_num_to_val(num_at(0, 0.0).max(0.0).sqrt())),
            FN_SIN => Ok(script_num_to_val(num_at(0, 0.0).sin())),
            FN_COS => Ok(script_num_to_val(num_at(0, 0.0).cos())),
            FN_RAND => {
                let word: u64 = self.next_rand_u64();
                let unit: f64 = ((word >> 11) as f64) * (1.0 / ((1u64 << 53) as f64));
                Ok(script_num_to_val(unit))
            }
            FN_RAND_INT => {
                let lo: i64 = num_at(0, 0.0) as i64;
                let hi: i64 = (num_at(1, lo as f64) as i64).max(lo);
                let span: u64 = hi.saturating_sub(lo).saturating_add(1).max(1) as u64;
                let picked: i64 = lo.saturating_add((self.next_rand_u64() % span) as i64);
                Ok(serde_json::Value::from(picked))
            }
            FN_STR => Ok(serde_json::Value::String(str_at(0))),
            FN_NUM => Ok(script_num_to_val(num_at(0, 0.0))),
            FN_KEYS => {
                let out: Vec<serde_json::Value> = match vals.first() {
                    Some(serde_json::Value::Object(m)) => m
                        .keys()
                        .map(|k: &String| serde_json::Value::String(k.clone()))
                        .collect(),
                    _ => Vec::new(),
                };
                Ok(serde_json::Value::Array(out))
            }
            FN_TOAST => {
                let msg: String = str_at(0);
                let Self { toast_message, .. } = self;
                *toast_message = Some(msg);
                Ok(serde_json::Value::Null)
            }
            DRAW_CLEAR => {
                let color: String = str_at(0);
                let Self {
                    canvas_size,
                    draw_commands,
                    ..
                } = self;
                if draw_commands.len() < SCRIPT_VM_MAX_DRAW_CMDS {
                    draw_commands.push(DynamicCanvas2dCommand::Rect {
                        x: 0.0,
                        y: 0.0,
                        w: canvas_size.0,
                        h: canvas_size.1,
                        radius: 0.0,
                        color,
                        tone: DynamicTone::Neutral,
                        filled: true,
                        stroke_width: 0.0,
                    });
                }
                Ok(serde_json::Value::Null)
            }
            DRAW_RECT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < SCRIPT_VM_MAX_DRAW_CMDS {
                    draw_commands.push(DynamicCanvas2dCommand::Rect {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 16.0) as f32,
                        h: num_at(3, 16.0) as f32,
                        radius: num_at(5, 0.0) as f32,
                        color: str_at(4),
                        tone: DynamicTone::Primary,
                        filled: true,
                        stroke_width: 0.0,
                    });
                }
                Ok(serde_json::Value::Null)
            }
            DRAW_RECT_STROKE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < SCRIPT_VM_MAX_DRAW_CMDS {
                    draw_commands.push(DynamicCanvas2dCommand::Rect {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 16.0) as f32,
                        h: num_at(3, 16.0) as f32,
                        radius: num_at(6, 0.0) as f32,
                        color: str_at(4),
                        tone: DynamicTone::Primary,
                        filled: false,
                        stroke_width: num_at(5, SCRIPT_VM_DEFAULT_STROKE_W as f64) as f32,
                    });
                }
                Ok(serde_json::Value::Null)
            }
            DRAW_CIRCLE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < SCRIPT_VM_MAX_DRAW_CMDS {
                    draw_commands.push(DynamicCanvas2dCommand::Circle {
                        cx: num_at(0, 0.0) as f32,
                        cy: num_at(1, 0.0) as f32,
                        r: num_at(2, 8.0) as f32,
                        color: str_at(3),
                        tone: DynamicTone::Primary,
                        filled: true,
                        stroke_width: 0.0,
                    });
                }
                Ok(serde_json::Value::Null)
            }
            DRAW_CIRCLE_STROKE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < SCRIPT_VM_MAX_DRAW_CMDS {
                    draw_commands.push(DynamicCanvas2dCommand::Circle {
                        cx: num_at(0, 0.0) as f32,
                        cy: num_at(1, 0.0) as f32,
                        r: num_at(2, 8.0) as f32,
                        color: str_at(3),
                        tone: DynamicTone::Primary,
                        filled: false,
                        stroke_width: num_at(4, SCRIPT_VM_DEFAULT_STROKE_W as f64) as f32,
                    });
                }
                Ok(serde_json::Value::Null)
            }
            DRAW_LINE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < SCRIPT_VM_MAX_DRAW_CMDS {
                    draw_commands.push(DynamicCanvas2dCommand::Line {
                        x1: num_at(0, 0.0) as f32,
                        y1: num_at(1, 0.0) as f32,
                        x2: num_at(2, 0.0) as f32,
                        y2: num_at(3, 0.0) as f32,
                        width: num_at(5, SCRIPT_VM_DEFAULT_STROKE_W as f64) as f32,
                        color: str_at(4),
                        tone: DynamicTone::Primary,
                    });
                }
                Ok(serde_json::Value::Null)
            }
            DRAW_TEXT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < SCRIPT_VM_MAX_DRAW_CMDS {
                    draw_commands.push(DynamicCanvas2dCommand::Text {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        text: str_at(2),
                        size: num_at(3, SCRIPT_VM_DEFAULT_TEXT_SIZE as f64) as f32,
                        color: str_at(4),
                        tone: DynamicTone::Neutral,
                    });
                }
                Ok(serde_json::Value::Null)
            }
            _ => Ok(serde_json::Value::Null),
        }
    }
}
