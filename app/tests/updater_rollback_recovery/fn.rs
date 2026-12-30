use super::*;

struct UpdaterTempDirGuard {
    dir: PathBuf,
}

impl Drop for UpdaterTempDirGuard {
    fn drop(&mut self) {
        let _: Result<(), io::Error> = fs::remove_dir_all(&self.dir);
    }
}

struct LoopbackReleaseServerGuard {
    stop_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for LoopbackReleaseServerGuard {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        if let Some(join) = self.handle.take() {
            let _: Result<(), Box<dyn Any + Send>> = join.join();
        }
    }
}

fn is_updater_node_visible(tree: &SceneTree, nid: NodeId) -> bool {
    let mut cur: Option<NodeId> = Some(nid);
    while let Some(id) = cur {
        let Some(node) = tree.get_node(id) else {
            return false;
        };
        if !node.get_alive() {
            return false;
        }
        if node.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        if node.style_ref().get_paint().get_opacity() <= 0.01 {
            return false;
        }
        cur = node.parent_id();
    }
    true
}

fn collect_visible_settings_texts(app: &App) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut texts: Vec<String> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !is_updater_node_visible(tree, nid) {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind() {
                    texts.push(txt.clone());
                }
            }
            texts
        },
        Vec::new(),
    )
}

#[test]
fn guest_hot_swap_enables_auto_rollback_clears_stale_sha256_and_renders_quarantine_and_switch() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("upd-rollback-ws");
    let home: PathBuf = make_app_temp_dir("upd-rollback-home");
    seed_sample_workspace(&ws);
    let _ws_guard: UpdaterTempDirGuard = UpdaterTempDirGuard { dir: ws.clone() };
    let _home_guard: UpdaterTempDirGuard = UpdaterTempDirGuard { dir: home.clone() };
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws,
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home))
            .expect("create host app for updater rollback recovery");
    let auto_rollback_enabled: bool = state
        .get_guest_hot_swap()
        .borrow()
        .get_config()
        .get_auto_rollback();
    assert!(auto_rollback_enabled);
    let data_dir: PathBuf = state.active_persistent_data_dir();
    let updates_dir: PathBuf = data_dir.join(UPDATER_DOWNLOAD_SUBDIR);
    let store: GuestPersistenceStore = GuestPersistenceStore::new(updates_dir);
    let lkg_bytes: Vec<u8> = b"\0asm\x01\0\0\0".to_vec();
    let lkg_sha: String = DynamicCrypto::sha256_hex(&lkg_bytes);
    let mut bad_bytes: Vec<u8> = lkg_bytes.clone();
    bad_bytes.extend_from_slice(&[0x00, 0x04, 0x02, b'q', b'1', 0x00]);
    let bad_sha: String = DynamicCrypto::sha256_hex(&bad_bytes);
    let _: GuestPersistenceMetadata = store
        .record_active("99.1.0", &lkg_sha, "", &lkg_bytes)
        .expect("record lkg wasm version");
    let _: GuestPersistenceMetadata = store
        .record_active("99.2.0", &bad_sha, "", &bad_bytes)
        .expect("record faulty wasm version");
    let _: GuestPersistenceMetadata = store
        .quarantine_and_rollback(&bad_sha)
        .expect("quarantine faulty wasm and rollback to lkg");
    let quarantined: Vec<String> = state.quarantined_app_wasm_sha256s();
    assert!(quarantined.contains(&bad_sha));
    let mut hist_active: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
        "99.1.0".to_string(),
        lkg_sha.clone(),
        "github".to_string(),
        "https://example.invalid/v99.1.0".to_string(),
        lkg_bytes.len() as u64,
        1_735_000_000_000,
        true,
    );
    let _: &mut GuestVersionHistoryEntry = &mut hist_active;
    let hist_prev: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
        "99.0.9".to_string(),
        DynamicCrypto::sha256_hex(b"\0asm\x01\0\0\0\x00\x01\x00"),
        "github".to_string(),
        "https://example.invalid/v99.0.9".to_string(),
        11,
        1_734_999_000_000,
        false,
    );
    let mut post_trap_snap: ReleaseUpdateSnapshot =
        state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = post_trap_snap
        .set_phase(ReleaseUpdatePhase::Failed)
        .set_sha256_verified(true)
        .set_error("guest trap detected; rolled back to built-in".to_string())
        .set_version_history(vec![hist_active.clone(), hist_prev.clone()]);
    let _: bool = state.get_release_update_snapshot().set(post_trap_snap);
    state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let verified_badge: &str = t(loc, I18N_KEY_SETTINGS_UPD_SHA256_OK);
    let quarantine_title: &str = t(loc, I18N_KEY_SETTINGS_UPD_QUARANTINED_TITLE);
    let history_title: &str = t(loc, I18N_KEY_SETTINGS_UPD_VERSION_HISTORY);
    let switch_label: &str = t(loc, I18N_KEY_SETTINGS_UPD_BTN_SWITCH);
    let failed_texts: Vec<String> = collect_visible_settings_texts(&app);
    assert!(
        !failed_texts
            .iter()
            .any(|txt: &String| txt.contains(verified_badge))
    );
    assert!(
        failed_texts
            .iter()
            .any(|txt: &String| txt.contains(quarantine_title))
    );
    let bad_prefix: &str = bad_sha.get(..12).unwrap_or(bad_sha.as_str());
    assert!(
        failed_texts
            .iter()
            .any(|txt: &String| txt.contains(bad_prefix))
    );
    assert!(
        failed_texts
            .iter()
            .any(|txt: &String| txt.contains(history_title))
    );
    assert!(
        failed_texts
            .iter()
            .any(|txt: &String| txt.contains(switch_label))
    );
    let mut stale_avail_snap: ReleaseUpdateSnapshot =
        state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = stale_avail_snap
        .set_phase(ReleaseUpdatePhase::Available)
        .set_sha256_verified(true)
        .set_error(String::new())
        .set_version_history(vec![hist_active, hist_prev]);
    let _: bool = state.get_release_update_snapshot().set(stale_avail_snap);
    let _: FrameStats = settle_app_animations(&mut app);
    let avail_texts: Vec<String> = collect_visible_settings_texts(&app);
    assert!(
        !avail_texts
            .iter()
            .any(|txt: &String| txt.contains(verified_badge))
    );
    assert!(state.switch_release_wasm_version(&bad_sha).is_err());
    assert!(state.switch_release_wasm_version("").is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn rollback_unmounts_release_hot_update_slot_and_keeps_check_download_functional() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("upd-slot-rollback-ws");
    let home: PathBuf = make_app_temp_dir("upd-slot-rollback-home");
    seed_sample_workspace(&ws);
    let _ws_guard: UpdaterTempDirGuard = UpdaterTempDirGuard { dir: ws.clone() };
    let _home_guard: UpdaterTempDirGuard = UpdaterTempDirGuard { dir: home.clone() };
    let ver_str: &str = "99.4.1";
    let ver_code: u64 = ReleaseInfo::version_code(ver_str);
    let good_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm(
        "euv-agent Rollback Recovery v99.4.1",
        ver_code,
        0x2563EB,
    );
    let good_sha: String = DynamicCrypto::sha256_hex(&good_wasm);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback server");
    listener
        .set_nonblocking(true)
        .expect("set listener nonblocking");
    let addr: SocketAddr = listener.local_addr().expect("read local addr");
    let stop_srv: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_flag: Arc<AtomicBool> = Arc::clone(&stop_srv);
    let srv_wasm: Vec<u8> = good_wasm.clone();
    let srv_sha: String = good_sha.clone();
    let handle: JoinHandle<()> = spawn(move || {
        while !stop_flag.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: io::Result<()> = stream.set_nonblocking(false);
                    let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf: [u8; 4096] = [0u8; 4096];
                    let n: usize = stream.read(&mut buf).unwrap_or(0);
                    let req_text: Cow<'_, str> = String::from_utf8_lossy(&buf[..n]);
                    let path: &str = req_text
                        .lines()
                        .next()
                        .and_then(|line: &str| line.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let (status, ctype, body): (&str, &str, Vec<u8>) =
                        if path.starts_with("/repos/") {
                            let json_body: String = json!([{
                                "tag_name": "v99.4.1",
                                "name": "v99.4.1",
                                "body": "rollback recovery test release",
                                "html_url": "https://example.invalid/r9941",
                                "published_at": "2026-12-20T00:00:00Z",
                                "prerelease": false,
                                "assets": [
                                    {
                                        "name": "euv-agent-99.4.1-dynamic.wasm",
                                        "browser_download_url": format!("http://{addr}/good.wasm"),
                                        "size": srv_wasm.len(),
                                        "content_type": "application/wasm"
                                    },
                                    {
                                        "name": "SHA256SUMS.txt",
                                        "browser_download_url": format!("http://{addr}/sums.txt"),
                                        "size": 128,
                                        "content_type": "text/plain"
                                    }
                                ]
                            }])
                            .to_string();
                            ("200 OK", "application/json", json_body.into_bytes())
                        } else if path == "/good.wasm" {
                            ("200 OK", "application/wasm", srv_wasm.clone())
                        } else if path == "/sums.txt" {
                            (
                                "200 OK",
                                "text/plain",
                                format!("{srv_sha}  euv-agent-99.4.1-dynamic.wasm\n").into_bytes(),
                            )
                        } else {
                            ("404 Not Found", "text/plain", b"not found".to_vec())
                        };
                    let head: String = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _: io::Result<()> = stream.write_all(head.as_bytes());
                    let _: io::Result<()> = stream.write_all(&body);
                    let _: io::Result<()> = stream.flush();
                }
                Err(_) => {
                    sleep(Duration::from_millis(5));
                }
            }
        }
    });
    let _srv_guard: LoopbackReleaseServerGuard = LoopbackReleaseServerGuard {
        stop_flag: stop_srv,
        handle: Some(handle),
    };
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws,
        PermissionMode::AutoSafe,
    );
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home))
            .expect("create host app for slot unmount rollback test");
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    state.set_release_update_api_base_url(format!("http://{addr}"));
    state.start_release_update_check();
    let chk_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < chk_deadline {
        let _: bool = state.poll_release_updater();
        let phase: ReleaseUpdatePhase = state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase();
        if phase == ReleaseUpdatePhase::Available || phase == ReleaseUpdatePhase::Failed {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::Available
    );
    state.start_release_download(ReleaseUpdateKind::WasmDynamic);
    let dl_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < dl_deadline {
        let _: bool = state.poll_release_updater();
        let phase: ReleaseUpdatePhase = state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase();
        if phase == ReleaseUpdatePhase::AppliedWasm || phase == ReleaseUpdatePhase::Failed {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::AppliedWasm
    );
    let applied_before_interact: u64 = hub.telemetry().get_untracked().get_components_applied();
    assert!(applied_before_interact >= 1);
    hub.dispatch_action(DynamicActionEvent::new(
        RELEASE_HOT_UPDATE_SLOT.to_string(),
        "wasm_interact".to_string(),
        "before-rollback".to_string(),
    ));
    let applied_after_interact: u64 = hub.telemetry().get_untracked().get_components_applied();
    assert_eq!(applied_after_interact, applied_before_interact + 1);
    state.rollback_release_app_wasm();
    let _: bool = state.poll_release_updater();
    hub.dispatch_action(DynamicActionEvent::new(
        RELEASE_HOT_UPDATE_SLOT.to_string(),
        "wasm_interact".to_string(),
        "after-rollback".to_string(),
    ));
    assert_eq!(
        hub.telemetry().get_untracked().get_components_applied(),
        applied_after_interact
    );
    state.restore_release_app_wasm();
    state.set_release_update_api_base_url(format!("http://{addr}"));
    state.start_release_update_check();
    let recheck_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < recheck_deadline {
        let _: bool = state.poll_release_updater();
        let phase: ReleaseUpdatePhase = state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase();
        if phase == ReleaseUpdatePhase::Available || phase == ReleaseUpdatePhase::Failed {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::Available
    );
    state.start_release_download(ReleaseUpdateKind::WasmDynamic);
    let redl_deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < redl_deadline {
        let _: bool = state.poll_release_updater();
        let phase: ReleaseUpdatePhase = state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase();
        if phase == ReleaseUpdatePhase::AppliedWasm || phase == ReleaseUpdatePhase::Failed {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::AppliedWasm
    );
    drop(hub);
    drop(app);
}
