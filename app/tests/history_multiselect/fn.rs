use super::*;

fn find_visible_text_bounds_hm(app: &App, needle: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.contains(needle)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((nid, bounds));
                    }
                }
            }
            None
        },
        None,
    )
}

fn find_a11y_contains_bounds_hm(app: &App, needle: &str) -> Option<(NodeId, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| -> Option<(NodeId, Rect)> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().contains(needle));
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((nid, bounds));
                    }
                }
            }
            None
        },
        None,
    )
}

fn click_rect_center_hm(app: &mut App, rect: Rect) {
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    let ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

fn long_press_rect_center_hm(app: &mut App, rect: Rect) {
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    let ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    let _: FrameStats = app.step_frame().unwrap();
    sleep(Duration::from_millis(HIST_LONG_PRESS_HOLD_MS + 60));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(app);
}

fn fire_system_back_hm(app: &mut App) {
    let next_seq: u64 = app
        .get_context()
        .get_system_back()
        .get_untracked()
        .saturating_add(1);
    let _: bool = app.get_context().get_system_back().set(next_seq);
    let _: FrameStats = settle_app_animations(app);
}

#[test]
fn long_press_enters_multi_select_and_suppresses_trailing_click_while_quick_tap_opens_thread() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("history-multiselect-longpress");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
    state.set_ui_locale(AppLocale::En);
    let t1: String = state.get_active_thread_id().get_untracked();
    assert!(state.rename_thread(&t1, "Alpha Thread"));
    let t2: String = state.create_new_thread();
    assert!(state.rename_thread(&t2, "Beta Thread"));
    let t3: String = state.create_new_thread();
    assert!(state.rename_thread(&t3, "Gamma Thread"));
    state.select_thread(&t1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_history_multi_select().get_untracked());
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    let (_, beta_rect): (NodeId, Rect) =
        find_a11y_contains_bounds_hm(&app, "Beta Thread").expect("Beta Thread row must be mounted");
    click_rect_center_hm(&mut app, beta_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_history_multi_select().get_untracked());
    assert_eq!(state.get_active_thread_id().get_untracked(), t2);
    let (_, alpha_rect): (NodeId, Rect) = find_a11y_contains_bounds_hm(&app, "Alpha Thread")
        .expect("Alpha Thread row must be mounted");
    let wid: WindowId = app.get_window_state().get_id();
    let ax: f32 = alpha_rect.get_x() + alpha_rect.get_width() * 0.5;
    let ay: f32 = alpha_rect.get_y() + alpha_rect.get_height() * 0.5;
    let down_ev: PointerEvent = PointerEvent::mouse(ax, ay);
    let drag_ev: PointerEvent = PointerEvent::mouse(ax, ay + 18.0);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, down_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, down_ev));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(wid, drag_ev));
    let _: FrameStats = app.step_frame().unwrap();
    sleep(Duration::from_millis(HIST_LONG_PRESS_HOLD_MS + 60));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(wid, drag_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_history_multi_select().get_untracked());
    let wid_cancel: WindowId = app.get_window_state().get_id();
    let leave_ev: PointerEvent = PointerEvent::mouse(ax + 500.0, ay + 500.0);
    app.dispatch_window_event(WindowEvent::PointerMove(wid_cancel, down_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid_cancel, down_ev));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(wid_cancel, leave_ev));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(wid_cancel, leave_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_history_multi_select().get_untracked());
    let (_, gamma_rect): (NodeId, Rect) = find_a11y_contains_bounds_hm(&app, "Gamma Thread")
        .expect("Gamma Thread row must be mounted");
    long_press_rect_center_hm(&mut app, gamma_rect);
    assert!(state.get_history_multi_select().get_untracked());
    let sel_after_lp: BTreeSet<String> = state.get_history_selected_ids().get_untracked();
    assert_eq!(sel_after_lp.len(), 1);
    assert!(sel_after_lp.contains(&t3));
    assert_eq!(state.get_active_thread_id().get_untracked(), t2);
    assert!(find_visible_text_bounds_hm(&app, "1 selected").is_some());
    assert!(find_visible_text_bounds_hm(&app, "Select All").is_some());
    assert!(find_visible_text_bounds_hm(&app, "Delete (1)").is_some());
    assert!(find_visible_text_bounds_hm(&app, "Cancel").is_some());
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0);
    let (_, alpha_rect_ms): (NodeId, Rect) = find_a11y_contains_bounds_hm(&app, "Alpha Thread")
        .expect("Alpha Thread row must remain mounted in multi-select");
    click_rect_center_hm(&mut app, alpha_rect_ms);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), t2);
    let sel_two: BTreeSet<String> = state.get_history_selected_ids().get_untracked();
    assert_eq!(sel_two.len(), 2);
    assert!(sel_two.contains(&t1));
    assert!(sel_two.contains(&t3));
    let (_, alpha_rect_ms2): (NodeId, Rect) = find_a11y_contains_bounds_hm(&app, "Alpha Thread")
        .expect("Alpha Thread row must remain mounted");
    click_rect_center_hm(&mut app, alpha_rect_ms2);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_history_selected_ids().get_untracked().len(), 1);
    let (_, gamma_rect_ms): (NodeId, Rect) = find_a11y_contains_bounds_hm(&app, "Gamma Thread")
        .expect("Gamma Thread row must remain mounted");
    click_rect_center_hm(&mut app, gamma_rect_ms);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_history_multi_select().get_untracked());
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    let (_, del_zero_rect): (NodeId, Rect) =
        find_visible_text_bounds_hm(&app, "Delete (0)").expect("Delete (0) button must be visible");
    click_rect_center_hm(&mut app, del_zero_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_threads().get_untracked().len(), 3);
    assert!(state.get_history_multi_select().get_untracked());
    let (_, sel_all_rect): (NodeId, Rect) =
        find_visible_text_bounds_hm(&app, "Select All").expect("Select All button must be visible");
    click_rect_center_hm(&mut app, sel_all_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_history_selected_ids().get_untracked().len(), 3);
    let (_, desel_all_rect): (NodeId, Rect) = find_visible_text_bounds_hm(&app, "Deselect All")
        .expect("Deselect All button must appear when all threads selected");
    click_rect_center_hm(&mut app, desel_all_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    let (_, cancel_rect): (NodeId, Rect) =
        find_visible_text_bounds_hm(&app, "Cancel").expect("Cancel button must be visible");
    click_rect_center_hm(&mut app, cancel_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_history_multi_select().get_untracked());
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    let (_, beta_gest_rect): (NodeId, Rect) =
        find_a11y_contains_bounds_hm(&app, "Beta Thread").expect("Beta Thread row must be mounted");
    let bx: f32 = beta_gest_rect.get_x() + beta_gest_rect.get_width() * 0.5;
    let by: f32 = beta_gest_rect.get_y() + beta_gest_rect.get_height() * 0.5;
    let b_ev: PointerEvent = PointerEvent::mouse(bx, by);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, b_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, b_ev));
    let _: FrameStats = app.step_frame().unwrap();
    let mut gesture_ev: GestureEvent = GestureEvent::default();
    let _: &mut GestureEvent = gesture_ev
        .set_sequence(1)
        .set_kind(GestureEventKind::LongPress)
        .set_origin(Point::new(bx, by))
        .set_position(Point::new(bx, by))
        .set_device(PointerDevice::Touch);
    let _: bool = app.get_context().get_gesture().set(Some(gesture_ev));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(wid, b_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_history_multi_select().get_untracked());
    assert!(
        state
            .get_history_selected_ids()
            .get_untracked()
            .contains(&t2)
    );
    state.exit_history_multi_select();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn batch_delete_selected_threads_handles_active_thread_all_threads_and_persists_cleanly() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("history-multiselect-batch-delete");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        create_agent_app_for_platform_with_home(spec.clone(), Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let t1: String = state.get_active_thread_id().get_untracked();
    assert!(state.rename_thread(&t1, "Thread One"));
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Marker One".to_string(),
        Vec::new(),
    );
    let t2: String = state.create_new_thread();
    assert!(state.rename_thread(&t2, "Thread Two"));
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Marker Two Surviving".to_string(),
        Vec::new(),
    );
    let t3: String = state.create_new_thread();
    assert!(state.rename_thread(&t3, "Thread Three"));
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Marker Three Deleted Active".to_string(),
        Vec::new(),
    );
    let t4: String = state.create_new_thread();
    assert!(state.rename_thread(&t4, "Thread Four Inactive"));
    state.select_thread(&t3);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_active_thread_id().get_untracked(), t3);
    state.enter_history_multi_select(&t4);
    assert_eq!(state.delete_selected_history_threads(), 1);
    assert_eq!(state.get_active_thread_id().get_untracked(), t3);
    assert!(!state.get_history_multi_select().get_untracked());
    assert_eq!(state.delete_threads_batch(&[]), 0);
    assert_eq!(
        state.delete_threads_batch(&["missing-thread".to_string()]),
        0
    );
    state.enter_history_multi_select("nonexistent-thread");
    assert!(state.get_history_multi_select().get_untracked());
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    state.toggle_history_thread_selection("nonexistent-thread");
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    assert_eq!(state.delete_selected_history_threads(), 0);
    state.enter_history_multi_select(&t3);
    state.toggle_history_thread_selection(&t1);
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, del_two_rect): (NodeId, Rect) =
        find_visible_text_bounds_hm(&app, "Delete (2)").expect("Delete (2) button must be mounted");
    click_rect_center_hm(&mut app, del_two_rect);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_history_multi_select().get_untracked());
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    let surviving: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    assert_eq!(surviving.len(), 1);
    assert_eq!(surviving[0].get_id().as_str(), t2.as_str());
    assert_eq!(state.get_active_thread_id().get_untracked(), t2);
    let active_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        active_msgs
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("Marker Two Surviving"))
    );
    assert!(
        !active_msgs
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("Marker Three Deleted Active"))
    );
    let run_states: BTreeMap<String, ThreadSidebarRuntime> =
        state.get_thread_run_states().get_untracked();
    assert!(!run_states.contains_key(&t1));
    assert!(!run_states.contains_key(&t3));
    let (_, reloaded_state): (App, AgentClientState) =
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
    let reloaded_threads: Vec<AgentConversationThread> =
        reloaded_state.get_threads().get_untracked();
    assert_eq!(reloaded_threads.len(), 1);
    assert_eq!(reloaded_threads[0].get_id().as_str(), t2.as_str());
    state.enter_history_multi_select(&t2);
    let deleted_all: usize = state.delete_selected_history_threads();
    assert_eq!(deleted_all, 1);
    assert!(!state.get_history_multi_select().get_untracked());
    let fresh_threads: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    assert_eq!(fresh_threads.len(), 1);
    let fresh_id: String = fresh_threads[0].get_id().clone();
    assert_ne!(fresh_id, t2);
    assert_eq!(state.get_active_thread_id().get_untracked(), fresh_id);
    assert!(state.get_chat_messages().get_untracked().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn system_back_exits_history_multi_select_before_dismissing_history_drawer() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("history-multiselect-system-back");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        840,
        900,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        create_agent_app_for_platform_with_home(spec, Some(home)).unwrap();
    let t1: String = state.get_active_thread_id().get_untracked();
    let _: String = state.create_new_thread();
    state.push_overlay(OverlayLayer::TabletHistoryDrawer);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    state.enter_history_multi_select(&t1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_history_multi_select().get_untracked());
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    fire_system_back_hm(&mut app);
    assert!(!state.get_history_multi_select().get_untracked());
    assert!(state.get_history_selected_ids().get_untracked().is_empty());
    assert!(state.get_tablet_history_drawer_open().get_untracked());
    fire_system_back_hm(&mut app);
    assert!(!state.get_tablet_history_drawer_open().get_untracked());
    state.push_overlay(OverlayLayer::TabletHistoryDrawer);
    let _: FrameStats = settle_app_animations(&mut app);
    state.enter_history_multi_select(&t1);
    let _: FrameStats = settle_app_animations(&mut app);
    state.close_overlay(OverlayLayer::TabletHistoryDrawer);
    assert!(!state.get_tablet_history_drawer_open().get_untracked());
    assert!(!state.get_history_multi_select().get_untracked());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn history_multiselect_i18n_keys_present_and_non_empty_in_all_eleven_locales() {
    let required_keys: [&str; 6] = [
        I18N_KEY_HISTORY_MULTI_SELECTED_COUNT,
        I18N_KEY_HISTORY_SELECT_ALL,
        I18N_KEY_HISTORY_DESELECT_ALL,
        I18N_KEY_HISTORY_DELETE_SELECTED,
        I18N_KEY_HISTORY_CANCEL_SELECT,
        I18N_KEY_HISTORY_LONG_PRESS_HINT,
    ];
    for locale_ref in AppLocale::all_concrete() {
        let locale: AppLocale = *locale_ref;
        for key in required_keys {
            let text: &str = t(locale, key);
            assert!(
                !text.trim().is_empty(),
                "missing or empty translation for {key} in {}",
                locale.tag()
            );
        }
    }
    assert_eq!(
        format_history_count_label(t(AppLocale::En, I18N_KEY_HISTORY_MULTI_SELECTED_COUNT), 2),
        "2 selected"
    );
    assert_eq!(
        format_history_count_label(t(AppLocale::En, I18N_KEY_HISTORY_DELETE_SELECTED), 3),
        "Delete (3)"
    );
    assert_eq!(format_history_count_label("Delete", 4), "Delete (4)");
}
