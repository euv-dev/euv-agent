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
