use super::*;

#[test]
fn openui_lang_parses_hoisted_components_actions_state_and_streaming_fences() {
    let program_src: &str = r#"
title = "Release Dashboard"
state = { count: 1, enabled: true, mode: "fast", notes: "" }
root = Stack([hdr, stats, controls, viz, extra, unknown_node], "vertical", 10)
hdr = Heading("EUV Agent Metrics", 2)
stats = Grid([m1, m2, b1], 3)
m1 = Metric("Latency", "12.7us", "success")
m2 = Metric("Cache Hit", "95%", "primary")
b1 = Badge("Production", "warning")
controls = Row([btn_send, btn_set, btn_inc, btn_tog, btn_copy, btn_url, btn_reset, btn_toast, inp, sw, sl, sel], 8)
btn_send = Button("Audit", @ToAssistant("Run full audit"), "primary")
btn_set = Button("Set", @Set("mode", "deep"), "secondary")
btn_inc = Button("Plus", @Increment("count", 2), "outline")
btn_tog = Button("Flip", @Toggle("enabled"), "ghost")
btn_copy = Button("Copy", @Copy("hello"), "outline")
btn_url = Button("Docs", @OpenUrl("https://devhub.vip", "DevHub"), "outline")
btn_reset = Button("Reset", @Reset(), "destructive")
btn_toast = Button("Ping", @CustomNotice("ok"), "outline")
inp = Input("notes", "Type notes...")
sw = Switch("enabled", "Auto")
sl = Slider("count", 0, 10, 1)
sel = Select("mode", ["fast", "deep"])
viz = Stack([al, pr, dv, cd, md, mm, ch, tb, kv, wv, sc, tx], "vertical", 6)
al = Alert("Ready", "All systems nominal", "success")
pr = Progress("0.85", "Build")
dv = Divider()
cd = Code("fn main() {}", "rust", "main.rs")
md = Markdown("**Bold** prose")
mm = Mermaid("graph TD; A-->B;")
ch = Chart("line", "FPS", [120, 180], ["Before", "After"])
tb = Table(["Name", "Status"], [["euv", "OK"]])
kv = KeyValues("Info", { version: "0.6.16", channel: "stable" })
wv = WebView("https://devhub.vip", "Portal", 360)
sc = Scroll([Card("Card Title", "Sub", [Text("Inside card", "muted")])], 240)
tx = Text("Monospace trace", "mono")
extra = Card("Compact Card", [Text("Quick body")])
unknown_node = CustomWidget("Graceful fallback")
"#;
    assert!(OpenUiLangParser::looks_like_openui(program_src));
    assert!(!OpenUiLangParser::looks_like_openui(
        r#"{"component":"card"}"#
    ));
    let parsed: OpenUiProgram = OpenUiLangParser::parse_program(program_src, false);
    assert_eq!(parsed.entry_ident(), OPENUI_ROOT_IDENT);
    assert!(parsed.problems().is_empty());
    assert!(parsed.bindings().len() >= 25);
    let block: DynamicUiBlock =
        OpenUiLangParser::compile_to_block(program_src, false).expect("compile OpenUI-Lang");
    match block {
        DynamicUiBlock::LiveEuvApp {
            title,
            initial_state,
            handlers,
            ..
        } => {
            assert_eq!(title, "Release Dashboard");
            assert_eq!(
                initial_state.get("enabled"),
                Some(&serde_json::Value::Bool(true))
            );
            assert_eq!(handlers.len(), 8);
        }
        other => panic!("expected LiveEuvApp, got {other:?}"),
    }

    let streaming_md: String = "Intro text\n\n```openui\nroot = Stack([hdr, pending_later])\nhdr = Heading(\"Live Partial\", 2)\npending_later = Text(\"unfin".to_string();
    let mid: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(&streaming_md);
    assert!(mid.get_has_pending_ui_stream());
    assert_eq!(mid.get_ui_block_count(), 1);
    assert!(
        mid.get_segments()
            .iter()
            .any(|seg: &ParsedResponseSegment| {
                matches!(
                    seg,
                    ParsedResponseSegment::UiBlock(DynamicUiBlock::LiveEuvApp { .. })
                )
            })
    );

    let closed_md: String =
        "Done:\n\n```openui\nroot = Row([b1])\nb1 = Badge(\"OK\", \"success\")\n```\n".to_string();
    let closed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(&closed_md);
    assert!(!closed.get_has_pending_ui_stream());
    assert_eq!(closed.get_ui_block_count(), 1);
}

#[test]
fn openui_lang_covers_edge_cases_escapes_errors_horizontal_stack_and_variants() {
    assert!(!OpenUiLangParser::looks_like_openui(""));
    assert!(!OpenUiLangParser::looks_like_openui(
        "just plain prose text"
    ));
    assert!(!OpenUiLangParser::looks_like_openui("[1, 2, 3]"));
    assert!(OpenUiLangParser::looks_like_openui("root = Text(\"hi\")"));

    let edge_program: &str = r#"
# hash comment line
title = "Escaped\nLine\t\"Quoted\"\\End"
state = { active: false, nothing: null, neg: -4.5, list: [1, 2, ], empty: {}, nested: { a: "x", b: 3 } }
root = Stack(
    [
        hrow,
        grid_box,
        btns,
        alerts,
        charts,
        txt_opts,
        raw_str,
        num_metric,
        cyc_a,
    ],
    "horizontal",
    8,
    { wrap: false }
)
hrow = Row([Text('single quoted'), Badge("Warn", "warning"), Badge("Err", "destructive"), Badge("Neutral", "neutral")], { gap: 4, wrap: true })
grid_box = Grid([Metric("Score", 99.5, "primary"), Progress(0.42, "Upload")], { columns: 2 })
btns = Row([
    Button("Sec", @Set("active", true), "secondary"),
    Button("Del", @Reset, "destructive"),
    Button("Gh", @Toggle("active"), "ghost"),
    Button("Out", @Increment("neg", 1.5), "outline"),
    Button("Fallback", @UnknownAct("ping")),
    Input(),
    Switch(),
    Slider("neg", -10, 10, 0.5),
    Select("choice", ["a", "b"])
])
alerts = Column([
    Alert("Danger", "Disk full", "destructive"),
    Alert("Info", "Check logs", "info"),
    Alert("Plain", "Note", "neutral")
])
charts = Column([
    Chart("bar", "Throughput", [10, 20], ["A", "B"]),
    Chart("pie", "Share", [30, 70], ["X", "Y"]),
    Chart("area", "Load", [1, 2], ["T1", "T2"]),
    Chart("unknown_kind", "Other", [5], ["K"])
])
txt_opts = Text("Code muted", { muted: true, monospace: true })
raw_str = "Direct string child"
num_metric = Heading("Sub", 3)
cyc_a = cyc_b
cyc_b = cyc_a
"#;
    let parsed: OpenUiProgram = OpenUiLangParser::parse_program(edge_program, false);
    assert_eq!(parsed.entry_ident(), OPENUI_ROOT_IDENT);
    let block: DynamicUiBlock =
        OpenUiLangParser::compile_to_block(edge_program, false).expect("compile edge program");
    assert!(matches!(block, DynamicUiBlock::LiveEuvApp { .. }));

    let empty_err: Result<DynamicUiBlock, String> =
        OpenUiLangParser::compile_to_block("   \n\n  ", false);
    assert!(empty_err.is_err());

    let bad_programs: [&str; 7] = [
        "root = Text(\"unterminated",
        "root = Stack([Text(\"a\")",
        "root = Text({ a 1 })",
        "root = Text({ a: 1 b: 2 })",
        "root = Text({ a: 1",
        "root = Text({ 123: \"bad\" })",
        "root = )",
    ];
    for bad in bad_programs {
        let p: OpenUiProgram = OpenUiLangParser::parse_program(bad, false);
        assert!(
            !p.problems().is_empty() || OpenUiLangParser::compile_to_block(bad, false).is_err()
        );
    }

    let unresolved: Result<DynamicUiBlock, String> =
        OpenUiLangParser::compile_to_block("root = missing_ref", false);
    assert!(unresolved.is_err());
    let streaming_partial: OpenUiProgram = OpenUiLangParser::parse_program(
        "first_node = Text(\"hello\")\nunfinished = Row([Text(\"x\"",
        true,
    );
    assert_eq!(streaming_partial.entry_ident(), "first_node");
    let compiled_first: DynamicUiBlock =
        OpenUiLangParser::compile_to_block("first_node = Text(\"hello\")", false)
            .expect("fallback first binding");
    assert!(matches!(compiled_first, DynamicUiBlock::LiveEuvApp { .. }));
}

#[test]
fn openui_progressive_streaming_renders_completed_list_items_before_eof() {
    let mid_stream: &str = r#"
title = "Live Feed"
root = Stack([
  Card("Row 1", [Text("First item ready")]),
  Card("Row 2", [Text("Second item ready")]),
  Card("Row 3", [Text("Still streami"#;
    let compiled: DynamicUiBlock =
        OpenUiLangParser::compile_to_block(mid_stream, true).expect("mid-stream list compiles");
    let DynamicUiBlock::LiveEuvApp { title, root, .. } = compiled else {
        panic!("expected LiveEuvApp");
    };
    assert_eq!(title, "Live Feed");
    let EuvDynamicNode::Column { children, .. } = root.as_ref() else {
        panic!("expected Column root");
    };
    assert!(children.len() >= 2);
    assert!(matches!(
        &children[0],
        EuvDynamicNode::Card { title, children: c, .. } if title == "Row 1" && c.len() == 1
    ));
    assert!(matches!(
        &children[1],
        EuvDynamicNode::Card { title, children: c, .. } if title == "Row 2" && c.len() == 1
    ));
    let md_stream: String = format!("Streaming now:\n\n```openui\n{mid_stream}");
    let parsed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(&md_stream);
    assert_eq!(parsed.get_ui_block_count(), 1);
    assert!(parsed.get_has_pending_ui_stream());
}

#[test]
fn openui_game_canvas_and_sandbox_script_vm_run_playable_game_and_enforce_safety() {
    let game_prog: &str = r##"
title = "Mini Snake"
state = {
  score: 0,
  dir: "right",
  head_x: 2,
  head_y: 2,
  food_x: 3,
  food_y: 2,
  trail: [{ x: 1, y: 2 }]
}
tick = Script("""
  if (state.dir == "right") { state.head_x += 1; }
  else if (state.dir == "left") { state.head_x -= 1; }
  else if (state.dir == "up") { state.head_y -= 1; }
  else if (state.dir == "down") { state.head_y += 1; }
  if (state.head_x == state.food_x && state.head_y == state.food_y) {
    state.score += 10;
    state.trail = push(state.trail, { x: state.head_x, y: state.head_y });
    state.food_x = rand_int(0, 10);
    toast("Scored " + str(state.score));
  }
""")
on_key = Script("""
  if (event.key == "ArrowDown") { state.dir = "down"; }
  else if (event.key == "ArrowUp") { state.dir = "up"; }
""")
draw = """
  clear("#0f172a");
  rect(state.head_x * 16, state.head_y * 16, 14, 14, "#22c55e", 4);
  rect_stroke(0, 0, width, height, "#334155", 2, 4);
  circle(state.food_x * 16 + 7, state.food_y * 16 + 7, 6, "#ef4444");
  circle_stroke(10, 10, 4, "#38bdf8", 1.5);
  line(0, 20, width, 20, "#1e293b", 1);
  for seg in state.trail {
    rect(seg.x * 16, seg.y * 16, 12, 12, "#16a34a", 2);
  }
  text(8, 8, "Score: " + str(state.score), 14, "#f8fafc");
"""
board = GameCanvas(320, 240, {
  bg: "#0f172a",
  fps: 10,
  on_tick: @tick,
  on_key: @on_key,
  draw: draw,
  controls: true
})
root = Stack([board])
"##;
    let block: DynamicUiBlock =
        OpenUiLangParser::compile_to_block(game_prog, false).expect("compile playable game");
    let DynamicUiBlock::LiveEuvApp {
        initial_state,
        root,
        handlers,
        ..
    } = block
    else {
        panic!("expected LiveEuvApp");
    };
    assert!(handlers.contains_key("tick"));
    assert!(handlers.contains_key("on_key"));
    let EuvDynamicNode::Column { children, .. } = root.as_ref() else {
        panic!("expected Column root");
    };
    let EuvDynamicNode::Canvas2d {
        draw_script,
        on_tick_handler,
        on_key_handler,
        tick_ms,
        interactive_controls,
        ..
    } = &children[0]
    else {
        panic!("expected Canvas2d");
    };
    assert_eq!(on_tick_handler, "tick");
    assert_eq!(on_key_handler, "on_key");
    assert_eq!(*tick_ms, 100);
    assert!(*interactive_controls);
    let tick_ops: &[DynamicLogicOp] = handlers.get("tick").expect("tick ops");
    let DynamicLogicOp::RunScript {
        code: tick_code, ..
    } = &tick_ops[0]
    else {
        panic!("expected RunScript");
    };
    let empty_ev: BTreeMap<String, Value> = BTreeMap::new();
    let step1: DynamicScriptExecResult =
        DynamicScriptVm::execute(tick_code, &initial_state, &empty_ev, (320.0, 240.0))
            .expect("run tick 1");
    assert_eq!(step1.get_next_state().get("head_x"), Some(&json!(3)));
    assert_eq!(step1.get_next_state().get("score"), Some(&json!(10)));
    assert_eq!(step1.try_get_toast_message().as_deref(), Some("Scored 10"));
    let draw_cmds: Vec<DynamicCanvas2dCommand> =
        DynamicScriptVm::render_canvas(draw_script, step1.get_next_state(), (320.0, 240.0))
            .expect("render game frame");
    assert!(draw_cmds.len() >= 8);
    let key_ops: &[DynamicLogicOp] = handlers.get("on_key").expect("key ops");
    let DynamicLogicOp::RunScript { code: key_code, .. } = &key_ops[0] else {
        panic!("expected key RunScript");
    };
    let mut key_ev: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = key_ev.insert("key".to_string(), Value::String("ArrowDown".to_string()));
    let after_key: DynamicScriptExecResult =
        DynamicScriptVm::execute(key_code, step1.get_next_state(), &key_ev, (320.0, 240.0))
            .expect("run key");
    assert_eq!(after_key.get_next_state().get("dir"), Some(&json!("down")));
    let inf_err: Result<DynamicScriptExecResult, String> = DynamicScriptVm::execute(
        "while (true) { let a = 1; }",
        &initial_state,
        &empty_ev,
        (320.0, 240.0),
    );
    assert!(inf_err.is_err());
    let div_err: Result<DynamicScriptExecResult, String> =
        DynamicScriptVm::execute("let x = 10 / 0;", &initial_state, &empty_ev, (320.0, 240.0));
    assert!(div_err.is_err());
    let math_res: DynamicScriptExecResult = DynamicScriptVm::execute(
        "let s = 0; for i in 0..5 { if (i == 2) { continue; } s += i; } let arr = slice([1,2,3,4], 1, 3); let arr2 = pop(remove(push(arr, 9), 0)); let v = clamp(abs(-5), min(1, 2), max(3, 4)) + floor(1.9) + ceil(1.1) + round(1.5) + sqrt(9) + sin(0) + cos(0) + len(keys({a: 1})) + num(\"4\"); let r = rand(); if (v > 0 && r >= 0.0) { return s + len(arr2); } return 0;",
        &initial_state,
        &empty_ev,
        (320.0, 240.0),
    )
    .expect("math and builtins");
    assert_eq!(
        math_res.try_get_return_value().as_ref(),
        Some(&serde_json::json!(9))
    );
}

#[test]
fn script_vm_full_lexer_parser_runtime_and_openui_handler_coverage() {
    let empty_state: BTreeMap<String, Value> = BTreeMap::new();
    let empty_ev: BTreeMap<String, Value> = BTreeMap::new();
    let big_src: String = "a".repeat(SCRIPT_VM_MAX_SOURCE_BYTES + 8);
    assert!(DynamicScriptVm::execute(&big_src, &empty_state, &empty_ev, (320.0, 240.0)).is_err());
    assert!(
        DynamicScriptVm::execute(
            "let s = \"unterminated",
            &empty_state,
            &empty_ev,
            (320.0, 240.0)
        )
        .is_err()
    );
    assert!(
        DynamicScriptVm::execute("let x = @@@;", &empty_state, &empty_ev, (320.0, 240.0)).is_err()
    );
    let full_prog: String = [
        "/* block comment */",
        "let esc = \"a\\nb\\rc\\td\\\\\\\"\\'x\"; // line comment",
        "let sq = 'single\\'ok';",
        "let n = 10; n += 5; n -= 3; n *= 2; n /= 4;",
        "let rem = 17 % 5; let neg = -rem;",
        "let logic = (n == 6) && (n != 5) && (n <= 6) && (n >= 6) && (n < 7) && (n > 5) || false;",
        "let flipped = !false;",
        "let obj = { score: n, nested: { tag: \"ok\" }, items: [10, 20, 30] };",
        "obj.score = obj.score + obj.items[1] + neg;",
        "let total = 0; for item in obj.items { if (item == 20) { continue; } total = total + item; }",
        "let w = 0; while (w < 5) { w += 1; if (w == 3) { break; } }",
        "let msg = str(total) + \":\" + obj.nested.tag + \":\" + esc + sq;",
        "if (logic && flipped) { state.result = obj.score; state.label = msg; state.w = w; toast(\"vm-ok\"); } else { state.result = 0; }",
        "clear(\"#111827\"); rect(4, 4, 20, 12, \"#22c55e\", 4); rect_stroke(2, 2, 24, 16, \"#38bdf8\", 2, 4);",
        "circle(40, 40, 8, \"#f59e0b\"); circle_stroke(60, 40, 10, \"#a855f7\", 2);",
        "line(0, 0, 50, 50, \"#ef4444\", 1.5); text(10, 10, \"HUD\", 12, \"#ffffff\");",
        "let ri = rand_int(1, 5); return state.result + ri;",
    ]
    .join("\n");
    let exec_res: DynamicScriptExecResult =
        DynamicScriptVm::execute(&full_prog, &empty_state, &empty_ev, (320.0, 240.0))
            .expect("full script should run");
    assert_eq!(exec_res.try_get_toast_message().as_deref(), Some("vm-ok"));
    assert_eq!(exec_res.get_next_state().get("w"), Some(&json!(3)));
    assert_eq!(exec_res.get_draw_commands().len(), 7);
    assert!(exec_res.try_get_return_value().is_some());
    assert!(
        DynamicScriptVm::execute("let x = 1 % 0;", &empty_state, &empty_ev, (320.0, 240.0))
            .is_err()
    );
    assert!(
        DynamicScriptVm::execute(
            "if (true) { let a = 1",
            &empty_state,
            &empty_ev,
            (320.0, 240.0)
        )
        .is_err()
    );
    let openui_variants: &str = r##"
root = Stack([cv, btn_s])
btn_s = Button("Run", @Script("state.ran = true;"), "primary")
cv = GameCanvas("Lab", 300, 180, Script("""clear("#000"); rect(1,1,10,10,"#fff");"""), { on_tick: Script("state.t = 1;"), on_key: "state.k = event.key;", on_pointer_down: @Set("down", true), on_pointer_move: "", tick_ms: 50, controls: true })
"##;
    let block: DynamicUiBlock = OpenUiLangParser::compile_to_block(openui_variants, false)
        .expect("compile canvas variants");
    match block {
        DynamicUiBlock::LiveEuvApp { handlers, .. } => {
            assert!(handlers.len() >= 3);
        }
        other => panic!("expected LiveEuvApp, got {other:?}"),
    }
    let salvage_partial: &str =
        "```openui\nroot = Stack([a, b])\na = Text(\"done\")\nb = Badge(\"partial\", \"succ";
    let parsed_salvage: ParsedAiResponse =
        DynamicUiBlock::parse_ai_response_segments(salvage_partial);
    assert!(parsed_salvage.get_has_pending_ui_stream());
    assert_eq!(parsed_salvage.get_ui_block_count(), 1);
    let nested_src: String = [
        "let s = \"hi\"; s += \"!\";",
        "let z = null; let b = false; let t = true;",
        "state.grid = 0; state.grid[0].x = 5; state.grid[2] = 7;",
        "let eq1 = (null == null) && (true == true) && (\"a\" == \"a\") && (1 == 1) && ([1] == [1]);",
        "let ne1 = (1 != \"1\") && (false != true) && (null != 0);",
        "let conds = 0; if (z) { conds = 1; } else if (b) { conds = 2; } else if (t) { conds = 3; } else { conds = 4; }",
        "let truthy_str = 0; if (\"ok\") { truthy_str = 1; }",
        "let falsy_str = 0; if (\"\") { falsy_str = 1; }",
        "let truthy_arr = 0; if ([1]) { truthy_arr = 1; }",
        "let falsy_arr = 0; if ([]) { falsy_arr = 1; }",
        "let truthy_obj = 0; if ({ a: 1 }) { truthy_obj = 1; }",
        "let falsy_obj = 0; if ({}) { falsy_obj = 1; }",
        "let n_bool = num(true) + num(false) + num(null) + num(\"bad\");",
        "let s_all = str(null) + str(true) + str(false) + str([1, 2]) + str({ a: 1 });",
        "let bad_idx = [1][99]; let empty_pop = pop([]); let sl_str = slice(\"abcdef\", 1, 4);",
        "state.out = s + str(conds + truthy_str + falsy_str + truthy_arr + falsy_arr + truthy_obj + falsy_obj + n_bool) + sl_str + s_all;",
        "if (eq1 && ne1 && bad_idx == null && len(empty_pop) == 0) { return state.grid[0].x; }",
        "return 0;",
    ]
    .join("\n");
    let nested_res: DynamicScriptExecResult =
        DynamicScriptVm::execute(&nested_src, &empty_state, &empty_ev, (320.0, 240.0))
            .expect("nested script conversions should succeed");
    assert_eq!(nested_res.try_get_return_value().as_ref(), Some(&json!(5)));
    assert!(
        DynamicScriptVm::execute(
            "let a = 1; a /= 0;",
            &empty_state,
            &empty_ev,
            (320.0, 240.0)
        )
        .is_err()
    );
    assert!(
        DynamicScriptVm::execute(
            "state.arr[-1] = 2;",
            &empty_state,
            &empty_ev,
            (320.0, 240.0)
        )
        .is_err()
    );
    let mut locals_map: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = locals_map.insert("event".to_string(), json!({ "k": "ArrowUp" }));
    let pipe_ops: Vec<DynamicLogicOp> = vec![DynamicLogicOp::RunScript {
        code: "state.hit = event.k; toast(\"pipe-ok\"); return 42;".to_string(),
        compiled: CompiledScriptCache::default(),
    }];
    let empty_handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    let pipe_report: DynamicLogicExecutionReport = DynamicUiBlock::execute_logic_pipeline(
        &pipe_ops,
        &empty_state,
        &empty_handlers,
        &empty_state,
        &locals_map,
        "pipe-app",
    );
    assert_eq!(pipe_report.get_state().get("hit"), Some(&json!("ArrowUp")));
    assert_eq!(pipe_report.get_toasts(), &vec!["pipe-ok".to_string()]);
    assert_eq!(pipe_report.get_result(), &json!(42));
    let salvage_triple: &str = "```openui\nroot = Stack([a, b])\na = Text(\"a\\\"b\")\nb = GameCanvas(\"g\", 200, 120, \"\"\"clear(\"#000\");\"\"\", { tick_ms:";
    let parsed_triple: ParsedAiResponse =
        DynamicUiBlock::parse_ai_response_segments(salvage_triple);
    assert!(parsed_triple.get_has_pending_ui_stream());
    let salvage_colon: &str = "```openui\nroot = Stack({ title:";
    let parsed_colon: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(salvage_colon);
    assert!(parsed_colon.get_has_pending_ui_stream());
    let extra_vm_src: String = [
        "state = 1;",
        "let arr = [10, 20,];",
        "let lens = arr.len + \"abc\".len + (42).x + len({ a: 1 }) + len(\"hi\") + len(42);",
        "let idx_tests = arr[-1] == null && { a: 9 }[\"a\"] == 9 && (42)[0] == null;",
        "let sc = (false && (1 / 0 == 0)) || (true || (1 / 0 == 0));",
        "let misc = len(push(42, 1)) + len(pop(42)) + len(remove(42, 0)) + len(slice(42, 0, 1)) + len(keys(42));",
        "let unk = unknown_fn(1);",
        "let acc = 0;",
        "for i in 0..5 { if (i == 2) { break; } acc += i; }",
        "for item in 42 { acc += 1; }",
        "for item in [1, 2, 3] { if (item == 2) { break; } acc += item; }",
        "state.extra_ok = idx_tests && sc && unk == null && lens > 0 && misc >= 1 && acc == 2;",
        "return;",
    ]
    .join("\n");
    let extra_vm_res: DynamicScriptExecResult =
        DynamicScriptVm::execute(&extra_vm_src, &empty_state, &empty_ev, (320.0, 240.0))
            .expect("extra vm paths should succeed");
    assert_eq!(
        extra_vm_res.get_next_state().get("extra_ok"),
        Some(&json!(true))
    );
    let ret_while: DynamicScriptExecResult = DynamicScriptVm::execute(
        "while (true) { return 7; }",
        &empty_state,
        &empty_ev,
        (320.0, 240.0),
    )
    .expect("while return should succeed");
    assert_eq!(ret_while.try_get_return_value().as_ref(), Some(&json!(7)));
    let ret_range: DynamicScriptExecResult = DynamicScriptVm::execute(
        "for i in 0..3 { return i + 10; }",
        &empty_state,
        &empty_ev,
        (320.0, 240.0),
    )
    .expect("range return should succeed");
    assert_eq!(ret_range.try_get_return_value().as_ref(), Some(&json!(10)));
    let ret_forin: DynamicScriptExecResult = DynamicScriptVm::execute(
        "for x in [9, 8] { return x; }",
        &empty_state,
        &empty_ev,
        (320.0, 240.0),
    )
    .expect("for-in return should succeed");
    assert_eq!(ret_forin.try_get_return_value().as_ref(), Some(&json!(9)));
    let bad_scripts: [&str; 8] = [
        "let x = a.123;",
        "let x =",
        "let x = { 1: 2 };",
        "let x = { a: 1 b: 2 };",
        "let x = { a: 1,",
        "let x = );",
        "let x = [1 2];",
        "let x = [1,",
    ];
    for bad in bad_scripts {
        assert!(DynamicScriptVm::execute(bad, &empty_state, &empty_ev, (320.0, 240.0)).is_err());
    }
}

#[test]
fn openui_stream_parser_compiled_script_and_extended_components() {
    let full_src: &str = r##"
state = { active_tab: 0, show_more: true, step: 1, items: ["alpha", "beta"] }
tabs_node = Tabs([Tab("Overview", [Text("Hi")]), { label: "Details", children: [Text("More")] }], { state_key: "active_tab" })
coll_node = Collapsible("Advanced", [Text("Inside")], true)
cond_node = Conditional("state.show_more", [Text("Visible")], [Text("Hidden")])
rep_node = Repeat("items", Text("{{item}}"), { item_var: "item", index_var: "idx", empty_text: "None" })
steps_node = Steps(["Plan", "Build", "Verify"], "state.step")
vp_node = Viewport3d("Model", "torus", "#38bdf8", { auto_rotate: true })
root = Column([tabs_node, coll_node, cond_node, rep_node, steps_node, vp_node])
"##;
    let mut parser: OpenUiStreamParser = OpenUiStreamParser::new();
    let split_mid: usize = full_src.len() / 2;
    parser.push_chunk(&full_src[..split_mid]);
    assert_eq!(parser.consumed_bytes(), split_mid);
    parser.feed_accumulated(full_src);
    assert_eq!(parser.consumed_bytes(), full_src.len());
    let compiled_block: DynamicUiBlock = parser.compile_live(true).expect("compile full stream");
    assert!(parser.last_valid_block().is_some());
    let DynamicUiBlock::LiveEuvApp { root, .. } = compiled_block else {
        panic!("expected LiveEuvApp");
    };
    let EuvDynamicNode::Column { children, .. } = root.as_ref() else {
        panic!("expected Column");
    };
    assert_eq!(children.len(), 6);
    assert!(matches!(children[0], EuvDynamicNode::Tabs { .. }));
    assert!(matches!(children[1], EuvDynamicNode::Collapsible { .. }));
    assert!(matches!(children[2], EuvDynamicNode::Conditional { .. }));
    assert!(matches!(children[3], EuvDynamicNode::Repeat { .. }));
    assert!(matches!(children[4], EuvDynamicNode::Steps { .. }));
    assert!(matches!(
        children[5],
        EuvDynamicNode::Viewport3d {
            shape: Dynamic3dShape::Torus,
            ..
        }
    ));
    parser.feed_accumulated("broken = ");
    assert!(parser.compile_live(false).is_err());
    let compiled_vm: CompiledScript = DynamicScriptVm::compile(
        "let cur = state.score + state[\"bonus\"] + event.delta + event[\"extra\"]; clear(\"#000000\"); rect(cur, 0, 10, 10, \"#ffffff\", 0); return cur;",
    )
    .expect("compile script");
    let mut st: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = st.insert("score".to_string(), json!(10));
    let _: Option<Value> = st.insert("bonus".to_string(), json!(5));
    let mut ev: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = ev.insert("delta".to_string(), json!(3));
    let _: Option<Value> = ev.insert("extra".to_string(), json!(2));
    let exec_res: DynamicScriptExecResult =
        DynamicScriptVm::execute_compiled(&compiled_vm, &st, &ev, (200.0, 100.0))
            .expect("exec compiled");
    assert_eq!(exec_res.try_get_return_value().as_ref(), Some(&json!(20)));
    let cmds: Vec<DynamicCanvas2dCommand> =
        DynamicScriptVm::render_canvas_compiled(&compiled_vm, &st, (200.0, 100.0))
            .expect("render compiled");
    assert_eq!(cmds.len(), 2);
}

#[test]
fn openui_stream_parser_edge_cases_and_node_aliases_coverage() {
    let mut parser: OpenUiStreamParser = OpenUiStreamParser::new();
    parser.push_chunk("");
    assert_eq!(parser.consumed_bytes(), 0);
    let multi_src: &str = concat!(
        "// leading line comment\n",
        "# hash comment\n",
        "state = { tab: 0, step: 2, items: [\"x\"] }\n",
        "tabs_a = Tabs([TabPane(\"One\", [Text(\"a \\\"escaped\\\"\")]), { title: \"Two\", children: [Text('b')] }, 99], { key: \"tab\" }) // trailing\n",
        "coll_a = Accordion(\"FAQ\", [Text(\"ans\")], { open: true })\n",
        "rep_default = Repeat(\"items\")\n",
        "rep_alias = Repeat(\"items\", Text(\"{{row}}\"), { as: \"row\", empty: \"none\" })\n",
        "steps_bad = Steps(123, { active_expr: \"state.step\" })\n",
        "vp_oct = Viewport3d(\"Oct\", { shape: \"octahedron\", color: \"#111\" })\n",
        "vp_sph = Viewport3d(\"Sph\", { shape: \"sphere\", accent: \"#222\" })\n",
        "vp_pyr = Viewport3d(\"Pyr\", { shape: \"pyramid\" })\n",
        "vp_cub = Viewport3d(\"Cub\", { shape: \"unknown\" })\n",
        "multiline_txt = Text(\"\"\"line1\n",
        "line2\"\"\")\n",
        "root = Column(\n",
        "  [tabs_a, coll_a, rep_default, rep_alias, steps_bad, vp_oct, vp_sph, vp_pyr, vp_cub, multiline_txt]\n",
        ")\n",
    );
    parser.push_chunk(multi_src);
    parser.feed_accumulated(multi_src);
    let ok_block: DynamicUiBlock = parser.compile_live(false).expect("compile full live");
    assert!(matches!(ok_block, DynamicUiBlock::LiveEuvApp { .. }));
    parser.push_chunk("extra = Text(\"\"\"part1\npart2");
    let salvaged: DynamicUiBlock = parser.compile_live(false).expect("salvage triple quote");
    assert!(matches!(salvaged, DynamicUiBlock::LiveEuvApp { .. }));
    let mut tail_parser: OpenUiStreamParser = OpenUiStreamParser::new();
    tail_parser.push_chunk("root = Column(\n  [Text(\"hi\")]");
    let live_mid: DynamicUiBlock = tail_parser.compile_live(false).expect("mid compile");
    assert!(matches!(live_mid, DynamicUiBlock::LiveEuvApp { .. }));
    tail_parser.push_chunk("\n)\ntail_txt = Text(\"end\")");
    let final_block: DynamicUiBlock = tail_parser.compile_live(true).expect("final tail compile");
    assert!(matches!(final_block, DynamicUiBlock::LiveEuvApp { .. }));
    let mut fallback_parser: OpenUiStreamParser = OpenUiStreamParser::new();
    fallback_parser.push_chunk("root = Text(\"ok\")\n");
    let _: DynamicUiBlock = fallback_parser.compile_live(false).expect("seed valid");
    fallback_parser.push_chunk("root = BrokenUnknown\n");
    let kept: DynamicUiBlock = fallback_parser
        .compile_live(false)
        .expect("fallback to last_valid_block");
    assert!(matches!(kept, DynamicUiBlock::LiveEuvApp { .. }));
}
