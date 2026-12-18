use super::*;

fn sample_snapshot_record(id: &str, label: &str, epoch_ms: u64) -> SessionSnapshotRecord {
    let mut cfg: SessionSnapshotConfig = SessionSnapshotConfig::default();
    let _: &mut SessionSnapshotConfig = cfg
        .set_workspace_path(Some("/tmp/ws-sample".to_string()))
        .set_permission_mode(Some(PermissionMode::AutoSafe))
        .set_model_profile_id(Some("prof-1".to_string()));
    let mut dyn_map: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    let mut app_vars: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = app_vars.insert("count".to_string(), json!(42));
    let _: Option<BTreeMap<String, Value>> = dyn_map.insert("app-1".to_string(), app_vars);
    let mut rec: SessionSnapshotRecord = SessionSnapshotRecord::new(
        SESSION_SNAPSHOT_SCHEMA_VERSION,
        id.to_string(),
        "thread-alpha".to_string(),
        "Alpha".to_string(),
        label.to_string(),
        SessionSnapshotTrigger::Manual,
    );
    let _: &mut SessionSnapshotRecord = rec
        .set_created_at("2026-12-18 12:00:00".to_string())
        .set_created_epoch_ms(epoch_ms)
        .set_raw_messages_json(vec![json!({"id": "m1", "content": label})])
        .set_composer_draft(format!("draft-{label}"))
        .set_config(cfg)
        .set_dynamic_ui_state(dyn_map)
        .set_memory_checkpoint_id(Some("mem-c2".to_string()))
        .set_orchestrator_checkpoint_id(Some("wf-1".to_string()))
        .set_orchestrator_checkpoint_json(Some("{\"version\":1}".to_string()));
    rec
}

#[test]
fn snapshot_store_round_trip_retention_and_selectors() {
    let dir: PathBuf = make_temp_dir("snap-store-rt");
    let mut bundle: SessionSnapshotBundle = SessionSnapshotBundle::new(
        SESSION_SNAPSHOT_SCHEMA_VERSION,
        "thread-alpha".to_string(),
        Vec::new(),
    );
    for idx in 1u64..=5u64 {
        let id: String = format!("snap-100-{idx}");
        let label: String = format!("step-{idx}");
        bundle.get_mut_snapshots().push(sample_snapshot_record(
            id.as_str(),
            label.as_str(),
            100 + idx,
        ));
    }
    SessionSnapshotStore::save_bundle(&dir, &bundle, 3).unwrap();
    let loaded: SessionSnapshotBundle = SessionSnapshotStore::load_bundle(&dir, "thread-alpha");
    assert_eq!(loaded.get_snapshots().len(), 3);
    assert_eq!(loaded.get_snapshots()[0].get_id(), "snap-100-3");
    assert_eq!(loaded.get_snapshots()[2].get_id(), "snap-100-5");
    assert_eq!(
        loaded.get_snapshots()[2].orchestrator_checkpoint_id_str(),
        Some("wf-1")
    );
    assert_eq!(
        loaded.get_snapshots()[2].memory_checkpoint_id_str(),
        Some("mem-c2")
    );
    let latest_idx: usize =
        SessionSnapshotStore::resolve_index(loaded.get_snapshots(), SNAPSHOT_SELECTOR_LATEST)
            .unwrap();
    assert_eq!(latest_idx, 2);
    assert_eq!(
        SessionSnapshotStore::resolve_index(loaded.get_snapshots(), "1").unwrap(),
        2
    );
    assert_eq!(
        SessionSnapshotStore::resolve_index(loaded.get_snapshots(), "3").unwrap(),
        0
    );
    assert_eq!(
        SessionSnapshotStore::resolve_index(loaded.get_snapshots(), "snap-100-4").unwrap(),
        1
    );
    assert!(SessionSnapshotStore::resolve_index(loaded.get_snapshots(), "snap-100-").is_err());
    assert!(SessionSnapshotStore::resolve_index(loaded.get_snapshots(), "99").is_err());
    let (removed, after): (SessionSnapshotRecord, SessionSnapshotBundle) =
        SessionSnapshotStore::delete(&dir, "thread-alpha", "2").unwrap();
    assert_eq!(removed.get_id(), "snap-100-4");
    assert_eq!(after.get_snapshots().len(), 2);
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn snapshot_store_recovers_from_bak_and_quarantines_double_corruption() {
    let dir: PathBuf = make_temp_dir("snap-store-bak");
    let rec1: SessionSnapshotRecord = sample_snapshot_record("snap-a", "first", 10);
    let rec2: SessionSnapshotRecord = sample_snapshot_record("snap-b", "second", 20);
    let _: SessionSnapshotBundle = SessionSnapshotStore::append(&dir, rec1, 16).unwrap();
    let _: SessionSnapshotBundle = SessionSnapshotStore::append(&dir, rec2, 16).unwrap();
    let path: PathBuf = SessionSnapshotStore::file_path_for_thread(&dir, "thread-alpha");
    fs::write(&path, b"{truncated-json").unwrap();
    let recovered: SessionSnapshotBundle = SessionSnapshotStore::load_bundle(&dir, "thread-alpha");
    assert_eq!(recovered.get_snapshots().len(), 1);
    assert_eq!(recovered.get_snapshots()[0].get_id(), "snap-a");
    let bak_path: PathBuf = PathBuf::from(format!("{}.bak", path.display()));
    fs::write(&path, b"corrupt-primary").unwrap();
    fs::write(&bak_path, b"corrupt-backup").unwrap();
    let empty: SessionSnapshotBundle = SessionSnapshotStore::load_bundle(&dir, "thread-alpha");
    assert!(empty.get_snapshots().is_empty());
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn http_stream_get_follows_redirect_streams_chunked_and_honors_cancel() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let server_handle: JoinHandle<()> = spawn(move || {
        for _ in 0..3 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut req_buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut req_buf).unwrap_or(0);
            let req_text: Cow<'_, str> = String::from_utf8_lossy(&req_buf[..n]);
            let resp: &[u8] = if req_text.starts_with("GET /redir ") {
                b"HTTP/1.1 302 Found\r\nLocation: /payload\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            } else if req_text.starts_with("GET /payload ") {
                b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\nConnection: close\r\n\r\nhello-world"
            } else {
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nchunk\r\n3\r\n-ok\r\n0\r\n\r\n"
            };
            let _: io::Result<()> = stream.write_all(resp);
            let _: io::Result<()> = stream.flush();
        }
    });
    let dir: PathBuf = make_temp_dir("http-stream-get");
    let dest: PathBuf = dir.join("nested").join("asset.bin");
    let cancel: AtomicBool = AtomicBool::new(false);
    let last_seen: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let last_seen_cb: Arc<AtomicU64> = Arc::clone(&last_seen);
    let redir_url: String = format!("http://{addr}/redir");
    let out: Vec<u8> = HttpRetryPolicy::stream_get(
        redir_url.as_str(),
        Some(dest.as_path()),
        &move |dl: u64, _: u64| {
            last_seen_cb.store(dl, Ordering::Release);
        },
        &cancel,
    )
    .unwrap();
    assert!(out.is_empty());
    assert_eq!(fs::read(&dest).unwrap(), b"hello-world");
    assert_eq!(last_seen.load(Ordering::Acquire), 11);
    let chunk_url: String = format!("http://{addr}/chunk");
    let mem: Vec<u8> =
        HttpRetryPolicy::stream_get(chunk_url.as_str(), None, &|_: u64, _: u64| {}, &cancel)
            .unwrap();
    assert_eq!(mem, b"chunk-ok");
    cancel.store(true, Ordering::Release);
    let cancelled: Result<Vec<u8>, String> =
        HttpRetryPolicy::stream_get(chunk_url.as_str(), None, &|_: u64, _: u64| {}, &cancel);
    assert!(cancelled.is_err());
    let _: bool = server_handle.join().is_ok();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn snapshot_store_covers_edge_stems_labels_and_selectors() {
    let dir: PathBuf = make_temp_dir("snap-store-edges");
    let fallback_path: PathBuf = SessionSnapshotStore::file_path_for_thread(&dir, "   ///   ");
    assert!(fallback_path.to_string_lossy().contains("thread"));
    let long_id: String = "a".repeat(200);
    let long_path: PathBuf = SessionSnapshotStore::file_path_for_thread(&dir, &long_id);
    assert!(long_path.file_stem().unwrap().len() < 200);
    let spaced: PathBuf = SessionSnapshotStore::file_path_for_thread(&dir, "id with spaces!");
    assert!(spaced.to_string_lossy().contains("id_with_spaces"));
    assert_eq!(
        SessionSnapshotStore::normalize_label("  ", SessionSnapshotTrigger::AutoBeforeClear, 1),
        SessionSnapshotTrigger::AutoBeforeClear.display_label()
    );
    assert!(
        SessionSnapshotStore::normalize_label("  ", SessionSnapshotTrigger::Manual, 3)
            .contains("#3")
    );
    assert_eq!(
        SessionSnapshotStore::normalize_label("  hi\nthere  ", SessionSnapshotTrigger::Manual, 1),
        "hi there"
    );
    assert!(SessionSnapshotStore::resolve_index(&[], "latest").is_err());
    let rec_a: SessionSnapshotRecord = sample_snapshot_record("snap-alpha", "A", 1);
    let rec_b: SessionSnapshotRecord = sample_snapshot_record("snap-beta", "B", 2);
    let recs: Vec<SessionSnapshotRecord> = vec![rec_a.clone(), rec_b.clone()];
    assert_eq!(SessionSnapshotStore::resolve_index(&recs, ""), Ok(1));
    assert_eq!(SessionSnapshotStore::resolve_index(&recs, "1"), Ok(1));
    assert_eq!(SessionSnapshotStore::resolve_index(&recs, "2"), Ok(0));
    assert_eq!(
        SessionSnapshotStore::resolve_index(&recs, "SNAP-ALPHA"),
        Ok(0)
    );
    assert_eq!(SessionSnapshotStore::resolve_index(&recs, "snap-b"), Ok(1));
    assert!(SessionSnapshotStore::resolve_index(&recs, "snap-").is_err());
    assert!(SessionSnapshotStore::resolve_index(&recs, "99").is_err());
    assert!(SessionSnapshotStore::resolve_index(&recs, "missing").is_err());
    let _: SessionSnapshotBundle =
        SessionSnapshotStore::append(&dir, sample_snapshot_record("s1", "1", 10), 2).unwrap();
    let _: SessionSnapshotBundle =
        SessionSnapshotStore::append(&dir, sample_snapshot_record("s2", "2", 20), 2).unwrap();
    let trimmed: SessionSnapshotBundle =
        SessionSnapshotStore::append(&dir, sample_snapshot_record("s3", "3", 30), 2).unwrap();
    assert_eq!(trimmed.get_snapshots().len(), 2);
    assert_eq!(trimmed.get_snapshots()[0].get_id(), "s2");
    let (removed, after): (SessionSnapshotRecord, SessionSnapshotBundle) =
        SessionSnapshotStore::delete(&dir, "thread-alpha", "1").unwrap();
    assert_eq!(removed.get_id(), "s3");
    assert_eq!(after.get_snapshots().len(), 1);
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}
