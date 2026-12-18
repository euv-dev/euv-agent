use super::*;

#[test]
fn parse_dynamic_hex_color_accepts_supported_rgb_and_rgba_forms() {
    let cases: [(&str, Color); 12] = [
        ("#abc", Color::rgb(170, 187, 204)),
        ("#ABC", Color::rgb(170, 187, 204)),
        ("#0fA", Color::rgb(0, 255, 170)),
        ("#000", Color::rgb(0, 0, 0)),
        ("#fff", Color::rgb(255, 255, 255)),
        ("#112233", Color::rgb(17, 34, 51)),
        ("#aBcDeF", Color::rgb(171, 205, 239)),
        ("#11223344", Color::rgba(17, 34, 51, 68)),
        ("#abcdef80", Color::rgba(171, 205, 239, 128)),
        ("#00000000", Color::rgba(0, 0, 0, 0)),
        ("#ffffffff", Color::rgba(255, 255, 255, 255)),
        (" \t#12AbEf\r\n ", Color::rgb(18, 171, 239)),
    ];
    for (raw, expected) in cases {
        assert_eq!(parse_dynamic_hex_color(raw), Some(expected), "{raw:?}");
    }
    assert_eq!(
        parse_dynamic_hex_color("\u{2003}#abc\u{2003}"),
        Some(Color::rgb(170, 187, 204))
    );
}

#[test]
fn parse_dynamic_hex_color_rejects_unicode_without_slicing_panics() {
    let cases: [&str; 18] = [
        "#éa",
        "#中",
        "#🔥",
        "#ééé",
        "#中中",
        "#🔥🔥",
        "#é12345",
        "#12345é",
        "#é123456",
        "#123456é",
        "#🔥12",
        "#🔥123",
        "#🔥1234",
        "#éa0",
        "#中00",
        "#🔥000",
        "＃abc",
        "#\u{a0}abc",
    ];
    for raw in cases {
        assert_eq!(parse_dynamic_hex_color(raw), None, "{raw:?}");
    }
}

#[test]
fn parse_dynamic_hex_color_rejects_invalid_digits_in_every_channel() {
    let cases: [&str; 18] = [
        "#g00",
        "#0g0",
        "#00g",
        "#-12",
        "#gg0000",
        "#00gg00",
        "#0000gg",
        "#112233g4",
        "#11223g44",
        "#1122g344",
        "#11g23344",
        "#1g223344",
        "#g1223344",
        "#1234567g",
        "#123456g7",
        "#12345g77",
        "#1234g777",
        "#12g34567",
    ];
    for raw in cases {
        assert_eq!(parse_dynamic_hex_color(raw), None, "{raw:?}");
    }
}

#[test]
fn parse_dynamic_hex_color_rejects_missing_prefix_and_wrong_lengths() {
    let cases: [&str; 13] = [
        "",
        " ",
        "#",
        "abc",
        "#1",
        "#12",
        "#1234",
        "#12345",
        "#1234567",
        "#123456789",
        "##abc",
        "# abc",
        "#a bc",
    ];
    for raw in cases {
        assert_eq!(parse_dynamic_hex_color(raw), None, "{raw:?}");
    }
}

#[test]
fn dynamic_renderer_maps_every_tone_chart_and_button_variant() {
    let tones: [(DynamicTone, EuvTone); 5] = [
        (DynamicTone::Neutral, EuvTone::Neutral),
        (DynamicTone::Primary, EuvTone::Primary),
        (DynamicTone::Success, EuvTone::Success),
        (DynamicTone::Warning, EuvTone::Warning),
        (DynamicTone::Destructive, EuvTone::Destructive),
    ];
    for (protocol_tone, ui_tone) in tones {
        assert_eq!(map_dynamic_tone(protocol_tone), ui_tone);
    }
    let charts: [(DynamicChartKind, EuvChartKind); 3] = [
        (DynamicChartKind::Bar, EuvChartKind::Bar),
        (DynamicChartKind::Line, EuvChartKind::Line),
        (DynamicChartKind::Area, EuvChartKind::Area),
    ];
    for (protocol_kind, ui_kind) in charts {
        assert_eq!(map_dynamic_chart_kind(protocol_kind), ui_kind);
    }
    let buttons: [(DynamicButtonVariant, EuvButtonVariant); 5] = [
        (DynamicButtonVariant::Primary, EuvButtonVariant::Primary),
        (DynamicButtonVariant::Secondary, EuvButtonVariant::Secondary),
        (DynamicButtonVariant::Outline, EuvButtonVariant::Outline),
        (
            DynamicButtonVariant::Destructive,
            EuvButtonVariant::Destructive,
        ),
        (DynamicButtonVariant::Ghost, EuvButtonVariant::Ghost),
    ];
    for (protocol_variant, ui_variant) in buttons {
        assert_eq!(map_dynamic_button_variant(protocol_variant), ui_variant);
    }
}

#[test]
fn dynamic_renderer_resolves_each_tone_from_the_live_palette() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Dark);
    let palette: ThemePalette = tokens.get_palette();
    assert_eq!(
        resolve_dynamic_tone_color(DynamicTone::Neutral, palette),
        palette.get_foreground()
    );
    assert_eq!(
        resolve_dynamic_tone_color(DynamicTone::Primary, palette),
        palette.get_primary()
    );
    assert_eq!(
        resolve_dynamic_tone_color(DynamicTone::Success, palette),
        palette.get_success()
    );
    assert_eq!(
        resolve_dynamic_tone_color(DynamicTone::Warning, palette),
        palette.get_warning()
    );
    assert_eq!(
        resolve_dynamic_tone_color(DynamicTone::Destructive, palette),
        palette.get_destructive()
    );
}

#[test]
fn merged_dynamic_state_preserves_base_and_overlays_scoped_locals() {
    let base: BTreeMap<String, Value> = BTreeMap::from([
        ("count".to_string(), Value::from(1)),
        ("name".to_string(), Value::from("base".to_string())),
    ]);
    let empty: BTreeMap<String, Value> = BTreeMap::new();
    assert_eq!(merged_dynamic_state(&base, &empty), base);
    let locals: BTreeMap<String, Value> = BTreeMap::from([
        ("count".to_string(), Value::from(2)),
        ("index".to_string(), Value::from(3)),
    ]);
    let merged: BTreeMap<String, Value> = merged_dynamic_state(&base, &locals);
    assert_eq!(merged.get("count"), Some(&Value::from(2)));
    assert_eq!(merged.get("name"), Some(&Value::from("base".to_string())));
    assert_eq!(merged.get("index"), Some(&Value::from(3)));
    assert_eq!(base.get("count"), Some(&Value::from(1)));
    assert!(!base.contains_key("index"));
}

#[test]
fn eval_dynamic_value_expr_covers_templates_json_expressions_and_fallbacks() {
    let state: BTreeMap<String, Value> = BTreeMap::from([
        ("name".to_string(), Value::from("Ada".to_string())),
        ("count".to_string(), Value::from(3)),
        ("payload".to_string(), json!({"ok": true})),
    ]);
    assert_eq!(
        DynamicUiBlock::eval_value_expr(" \t\n ", &state),
        Value::Null
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr("Hello {{name}}", &state),
        Value::from("Hello Ada".to_string())
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr(r#"{"ok":true}"#, &state),
        json!({"ok": true})
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr("[1,2]", &state),
        Value::from(vec![Value::from(1), Value::from(2)])
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr("{{payload}}", &state),
        json!({"ok": true})
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr("state.count + 2", &state),
        Value::from(5)
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr("true", &state),
        Value::Bool(true)
    );
    assert_eq!(DynamicUiBlock::eval_value_expr("null", &state), Value::Null);
    assert_eq!(
        DynamicUiBlock::eval_value_expr("'hi'", &state),
        Value::from("hi".to_string())
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr("{broken}", &state),
        Value::from("{broken}".to_string())
    );
    assert_eq!(
        DynamicUiBlock::eval_value_expr("literal", &state),
        Value::from("literal".to_string())
    );
}

#[test]
fn eval_dynamic_index_expr_covers_numeric_string_template_and_invalid_branches() {
    let state: BTreeMap<String, Value> = BTreeMap::from([
        ("idx".to_string(), Value::from(5)),
        ("fraction".to_string(), Value::from(2.6)),
        ("negative".to_string(), Value::from(-1)),
    ]);
    assert_eq!(eval_dynamic_index_expr("", &state), None);
    assert_eq!(eval_dynamic_index_expr("0", &state), Some(0));
    assert_eq!(eval_dynamic_index_expr("state.idx", &state), Some(5));
    assert_eq!(eval_dynamic_index_expr("state.fraction", &state), Some(3));
    assert_eq!(eval_dynamic_index_expr("state.negative", &state), None);
    assert_eq!(eval_dynamic_index_expr("' 4 '", &state), Some(4));
    assert_eq!(eval_dynamic_index_expr("{{idx}}", &state), Some(5));
    assert_eq!(eval_dynamic_index_expr("bogus", &state), None);
    assert_eq!(eval_dynamic_index_expr("null", &state), None);
}

#[test]
fn dynamic_3d_meshes_have_finite_vertices_and_valid_triangle_indices() {
    let cases: [(Dynamic3dShape, usize, usize); 5] = [
        (Dynamic3dShape::Cube, 8, 12),
        (Dynamic3dShape::Octahedron, 6, 8),
        (Dynamic3dShape::Pyramid, 5, 6),
        (Dynamic3dShape::Sphere, 108, 192),
        (Dynamic3dShape::Torus, 96, 192),
    ];
    for (shape, expected_vertices, expected_triangles) in cases {
        let (vertices, triangles): (Vec<[f32; 3]>, Vec<[usize; 3]>) = build_dynamic_3d_mesh(shape);
        assert_eq!(vertices.len(), expected_vertices, "{shape:?}");
        assert_eq!(triangles.len(), expected_triangles, "{shape:?}");
        for vertex in &vertices {
            assert!(
                vertex.iter().all(|coordinate: &f32| coordinate.is_finite()),
                "{shape:?}"
            );
        }
        for triangle in triangles {
            assert!(
                triangle.iter().all(|index: &usize| *index < vertices.len()),
                "{shape:?}"
            );
        }
    }
}

#[test]
fn dynamic_3d_painting_emits_clipped_triangles_and_wireframes_for_every_shape() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let bounds: Rect = Rect::new(0.0, 0.0, 320.0, 240.0);
    let shapes: [(Dynamic3dShape, usize); 5] = [
        (Dynamic3dShape::Cube, 12),
        (Dynamic3dShape::Octahedron, 8),
        (Dynamic3dShape::Pyramid, 6),
        (Dynamic3dShape::Sphere, 192),
        (Dynamic3dShape::Torus, 192),
    ];
    for (shape, triangle_count) in shapes {
        let mut display_list: DisplayList = DisplayList::default();
        let (verts, tris): (Vec<[f32; 3]>, Vec<[usize; 3]>) = build_dynamic_3d_mesh(shape);
        paint_dynamic_viewport_3d(
            &mut display_list,
            bounds,
            &verts,
            &tris,
            (0.7, -0.4),
            Color::rgb(34, 197, 94),
            palette,
        );
        assert_eq!(display_list.len(), 2 + triangle_count * 4, "{shape:?}");
        assert!(matches!(
            display_list.get_commands().first(),
            Some(DrawCommand::PushClip(_))
        ));
        assert!(matches!(
            display_list.get_commands().last(),
            Some(DrawCommand::PopClip)
        ));
        let emitted_triangles: usize = display_list
            .get_commands()
            .iter()
            .filter(|command: &&DrawCommand| matches!(command, DrawCommand::Triangle { .. }))
            .count();
        assert_eq!(emitted_triangles, triangle_count, "{shape:?}");
    }
}

#[test]
fn chrome_scroll_tracker_guards_disabled_forced_and_non_finite_samples() {
    let mut tracker: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    tracker.reset_with_suppression(2);
    assert!(!tracker.get_has_sample());
    assert_eq!(tracker.get_last_scroll_y(), 0.0);
    assert_eq!(tracker.get_accum_delta_y(), 0.0);
    assert_eq!(tracker.get_suppress_hide_ticks(), 2);
    assert_eq!(tracker.on_scroll(100.0, 20.0, false, false, false), None);
    assert_eq!(tracker.get_accum_delta_y(), 0.0);
    assert_eq!(tracker.get_suppress_hide_ticks(), 0);
    tracker.reset_with_suppression(2);
    assert_eq!(
        tracker.on_scroll(100.0, 20.0, true, true, true),
        Some(false)
    );
    assert_eq!(tracker.get_accum_delta_y(), 0.0);
    assert_eq!(tracker.get_suppress_hide_ticks(), 0);
    let mut non_finite: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(
        non_finite.on_scroll(f32::NAN, f32::NAN, false, true, false),
        None
    );
    assert!(non_finite.get_has_sample());
    assert_eq!(non_finite.get_last_scroll_y(), 0.0);
    assert_eq!(
        non_finite.on_scroll(100.0, f32::NAN, false, true, false),
        Some(true)
    );
    assert_eq!(
        non_finite.on_scroll(f32::INFINITY, 10.0, true, true, false),
        Some(false)
    );
    assert_eq!(non_finite.get_last_scroll_y(), 0.0);
}

#[test]
fn chrome_scroll_tracker_covers_first_sample_and_small_delta_guards() {
    let mut at_top: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(at_top.on_scroll(0.0, 10.0, false, true, false), None);
    assert_eq!(at_top.on_scroll(0.0, -10.0, true, true, false), Some(false));
    assert_eq!(at_top.get_accum_delta_y(), 0.0);
    assert_eq!(at_top.get_suppress_hide_ticks(), 0);
    let mut small_event: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(small_event.on_scroll(10.0, 0.5, false, true, false), None);
    assert_eq!(small_event.get_accum_delta_y(), 0.0);
    let mut small_raw: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(small_raw.on_scroll(100.0, 10.0, false, true, false), None);
    assert_eq!(small_raw.on_scroll(100.0, 0.4, false, true, false), None);
    assert_eq!(small_raw.get_accum_delta_y(), 10.0);
}

#[test]
fn chrome_scroll_tracker_prefers_raw_delta_and_reverses_accumulation() {
    let mut tracker: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(tracker.on_scroll(100.0, 10.0, false, true, false), None);
    assert_eq!(
        tracker.on_scroll(110.0, -20.0, false, true, false),
        Some(true)
    );
    assert_eq!(tracker.get_accum_delta_y(), 0.0);
    let mut reversing: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(reversing.on_scroll(100.0, 10.0, false, true, false), None);
    assert_eq!(reversing.on_scroll(90.0, -10.0, false, true, false), None);
    assert_eq!(reversing.get_accum_delta_y(), -10.0);
    assert_eq!(
        reversing.on_scroll(110.0, 20.0, false, true, false),
        Some(true)
    );
    assert_eq!(reversing.get_accum_delta_y(), 0.0);
}

#[test]
fn chrome_scroll_tracker_consumes_and_clears_suppression_by_direction() {
    let mut downward: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    downward.reset_with_suppression(2);
    assert_eq!(downward.on_scroll(100.0, 20.0, false, true, false), None);
    assert_eq!(downward.get_suppress_hide_ticks(), 1);
    assert_eq!(downward.on_scroll(120.0, 20.0, false, true, false), None);
    assert_eq!(downward.get_suppress_hide_ticks(), 0);
    assert_eq!(
        downward.on_scroll(140.0, 20.0, false, true, false),
        Some(true)
    );
    let mut upward: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    upward.reset_with_suppression(2);
    assert_eq!(upward.on_scroll(100.0, 20.0, true, true, false), None);
    assert_eq!(upward.get_suppress_hide_ticks(), 1);
    assert_eq!(
        upward.on_scroll(80.0, -20.0, true, true, false),
        Some(false)
    );
    assert_eq!(upward.get_suppress_hide_ticks(), 0);
    assert_eq!(upward.get_accum_delta_y(), 0.0);
}

#[test]
fn chrome_scroll_tracker_enforces_top_minimum_and_hide_reveal_thresholds() {
    let mut below_minimum: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(
        below_minimum.on_scroll(40.0, 20.0, false, true, false),
        None
    );
    assert_eq!(below_minimum.get_accum_delta_y(), 20.0);
    assert_eq!(below_minimum.on_scroll(40.0, 0.0, false, true, false), None);
    assert_eq!(
        below_minimum.on_scroll(49.0, 0.1, false, true, false),
        Some(true)
    );
    let mut top_reset: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    top_reset.reset_with_suppression(2);
    assert_eq!(top_reset.on_scroll(100.0, 20.0, false, true, false), None);
    assert_eq!(
        top_reset.on_scroll(16.0, 0.0, true, true, false),
        Some(false)
    );
    assert_eq!(top_reset.get_accum_delta_y(), 0.0);
    assert_eq!(top_reset.get_suppress_hide_ticks(), 0);
    let mut hidden_downward: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(
        hidden_downward.on_scroll(100.0, 20.0, true, true, false),
        None
    );
    assert_eq!(hidden_downward.get_accum_delta_y(), 20.0);
    let mut exact_reveal: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(
        exact_reveal.on_scroll(100.0, -12.0, true, true, false),
        Some(false)
    );
    let mut below_reveal: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(
        below_reveal.on_scroll(100.0, -11.9, true, true, false),
        None
    );
}

#[test]
fn state_viewport_and_formatting_helpers_cover_boundaries() {
    assert_eq!(
        AgentClientState::classify_viewport(1024.0),
        WorkspaceViewportMode::Desktop
    );
    assert_eq!(
        AgentClientState::classify_viewport(1023.9),
        WorkspaceViewportMode::Tablet
    );
    assert_eq!(
        AgentClientState::classify_viewport(768.0),
        WorkspaceViewportMode::Tablet
    );
    assert_eq!(
        AgentClientState::classify_viewport(767.9),
        WorkspaceViewportMode::Mobile
    );
    assert_eq!(
        AgentClientState::classify_viewport(f32::NAN),
        WorkspaceViewportMode::Mobile
    );
    assert_eq!(
        AgentClientState::classify_viewport(f32::INFINITY),
        WorkspaceViewportMode::Desktop
    );
    let elapsed_cases: [(u64, &str); 7] = [
        (0, "0s"),
        (59, "59s"),
        (60, "1m 00s"),
        (65, "1m 05s"),
        (3599, "59m 59s"),
        (3600, "1h 00m"),
        (3720, "1h 02m"),
    ];
    for (seconds, expected) in elapsed_cases {
        assert_eq!(AgentClientState::format_elapsed_compact(seconds), expected);
    }
    let token_cases: [(u64, &str); 6] = [
        (999, "999"),
        (1000, "1.0k"),
        (2450, "2.5k"),
        (999999, "1000.0k"),
        (1000000, "1.0M"),
        (1500000, "1.5M"),
    ];
    for (tokens, expected) in token_cases {
        assert_eq!(AgentClientState::format_compact_tokens(tokens), expected);
    }
    assert_eq!(AgentClientState::format_compact_duration(0), "0ms");
    assert_eq!(AgentClientState::format_compact_duration(999), "999ms");
    assert_eq!(AgentClientState::format_compact_duration(1000), "1.0s");
    assert_eq!(AgentClientState::format_compact_duration(1420), "1.4s");
}

#[test]
fn state_token_estimation_handles_empty_ascii_cjk_and_mixed_text() {
    let cases: [(&str, u64); 9] = [
        ("", 0),
        (" \t\n ", 0),
        ("abcd", 1),
        ("abcde", 2),
        ("中", 1),
        ("中文", 2),
        ("中文字", 2),
        ("abcd中", 2),
        ("🔥", 1),
    ];
    for (text, expected) in cases {
        assert_eq!(
            AgentClientState::estimate_text_tokens(text),
            expected,
            "{text:?}"
        );
    }
}

#[test]
fn dynamic_logic_ops_full_executes_loops_transforms_handlers_and_syncs_telemetry() {
    let dir: PathBuf = env::temp_dir().join("euv-agent-dyn-logic-full");
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    let state: AgentClientState = AgentClientState::initialize(
        dir.clone(),
        Some(dir.clone()),
        DevicePlatform::MacOs,
        PermissionMode::default(),
    );
    let mut init_map: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = init_map.insert(
        "items".to_string(),
        json!([
            {"id": 1, "name": "Alpha", "score": 30},
            {"id": 2, "name": "Beta", "score": 95},
            {"id": 3, "name": "Gamma", "score": 60}
        ]),
    );
    let _: Option<Value> = init_map.insert("total".to_string(), json!(0));
    let mut handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    let _: Option<Vec<DynamicLogicOp>> = handlers.insert(
        "sum_top".to_string(),
        vec![
            DynamicLogicOp::FilterItems {
                source_key: "items".to_string(),
                target_key: "high".to_string(),
                item_var: "item".to_string(),
                predicate_expr: "item.score >= 50".to_string(),
            },
            DynamicLogicOp::SortItems {
                key: "high".to_string(),
                by_field: "score".to_string(),
                descending: true,
            },
            DynamicLogicOp::ForEach {
                items_expr: "high".to_string(),
                item_var: "row".to_string(),
                index_var: "idx".to_string(),
                ops: vec![DynamicLogicOp::EvalExpr {
                    target_key: "total".to_string(),
                    expr: "total + row.score".to_string(),
                }],
            },
            DynamicLogicOp::SetPath {
                path: "meta.top_name".to_string(),
                value_expr: "high[0].name".to_string(),
            },
            DynamicLogicOp::EmitEvent {
                event_type: "custom".to_string(),
                target_id: "summary_btn".to_string(),
                payload_expr: "total".to_string(),
            },
        ],
    );
    state.register_dynamic_app("perf_app", "Perf App", &init_map, &handlers);
    let app_state_sig: Signal<BTreeMap<String, Value>> = Signal::new(init_map.clone());
    let toast_sig: Signal<String> = Signal::new(String::new());
    let call_ops: Vec<DynamicLogicOp> = vec![DynamicLogicOp::CallHandler {
        handler_id: "sum_top".to_string(),
        args: BTreeMap::new(),
    }];
    execute_dynamic_logic_ops_full(
        &call_ops,
        app_state_sig,
        toast_sig,
        &state,
        0,
        (
            &handlers,
            &init_map,
            &BTreeMap::new(),
            "perf_app",
            "Perf App",
        ),
    );
    let final_state: BTreeMap<String, Value> = app_state_sig.get_untracked();
    assert_eq!(final_state.get("total"), Some(&json!(155)));
    assert_eq!(
        final_state
            .get("meta")
            .and_then(|v: &Value| v.get("top_name")),
        Some(&json!("Beta"))
    );
    let snap: DynamicAppRuntimeSnapshot = state
        .get_engine()
        .get_dynamic_app_snapshot("perf_app")
        .unwrap();
    assert_eq!(snap.get_state().get("total"), Some(&json!(155)));
    let events: Vec<DynamicUiEventRecord> =
        state
            .get_engine()
            .query_dynamic_ui_events(Some("perf_app"), Some("custom"), 5);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].get_payload(), &json!(155));
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn execute_dynamic_logic_ops_full_covers_side_effect_variants() {
    let dir: PathBuf = env::temp_dir().join("euv-agent-dyn-logic-effects");
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    let state: AgentClientState = AgentClientState::initialize(
        dir.clone(),
        Some(dir.clone()),
        DevicePlatform::MacOs,
        PermissionMode::default(),
    );
    let init_map: BTreeMap<String, Value> = BTreeMap::new();
    let handlers: BTreeMap<String, Vec<DynamicLogicOp>> = BTreeMap::new();
    let app_state_sig: Signal<BTreeMap<String, Value>> = Signal::new(init_map.clone());
    let toast_sig: Signal<String> = Signal::new(String::new());
    let ops: Vec<DynamicLogicOp> = vec![
        DynamicLogicOp::CloseWebView,
        DynamicLogicOp::SendPrompt {
            prompt_expr: "'   '".to_string(),
        },
        DynamicLogicOp::SendPrompt {
            prompt_expr: "'/lang en'".to_string(),
        },
    ];
    execute_dynamic_logic_ops_full(
        &ops,
        app_state_sig,
        toast_sig,
        &state,
        0,
        (
            &handlers,
            &init_map,
            &BTreeMap::new(),
            "eff_app",
            "Effects App",
        ),
    );
    assert_eq!(state.active_locale_untracked(), AppLocale::En);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
