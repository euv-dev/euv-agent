use super::*;

#[test]
fn analytics_store_persists_atomically_and_aggregates_all_five_granularities_heatmap_and_models() {
    let dir: PathBuf = make_temp_dir("analytics-store");
    let file_path: PathBuf = dir.join(ANALYTICS_FILE_NAME);
    let store: AnalyticsStore = AnalyticsStore::open(file_path.clone());
    assert_eq!(store.event_count(), 0);
    let now_utc: u64 = (days_from_civil(2025, 6, 15) * 86_400 + 14 * 3_600 + 30 * 60) as u64;
    let mut ev1: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = ev1
        .set_timestamp_epoch_secs(now_utc - 120)
        .set_thread_id("thread-alpha".to_string())
        .set_thread_title("Refactor Engine".to_string())
        .set_provider_name("OpenAI".to_string())
        .set_model_id("gpt-4o".to_string())
        .set_prompt_tokens(1_000)
        .set_completion_tokens(500)
        .set_total_tokens(1_500)
        .set_elapsed_ms(800)
        .set_tool_calls(2)
        .set_success(true)
        .set_source(UsageEventSource::Chat);
    let mut ev2: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = ev2
        .set_timestamp_epoch_secs(now_utc - 3_600 * 3)
        .set_thread_id("thread-alpha".to_string())
        .set_thread_title("Refactor Engine".to_string())
        .set_provider_name("Anthropic".to_string())
        .set_model_id("claude-3-7-sonnet".to_string())
        .set_prompt_tokens(2_000)
        .set_completion_tokens(1_000)
        .set_total_tokens(3_000)
        .set_elapsed_ms(1_200)
        .set_tool_calls(1)
        .set_success(true)
        .set_source(UsageEventSource::SubAgent);
    let mut ev3: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = ev3
        .set_timestamp_epoch_secs(now_utc - 86_400 * 5)
        .set_thread_id("thread-beta".to_string())
        .set_thread_title("Nightly Audit".to_string())
        .set_provider_name("OpenAI".to_string())
        .set_model_id("gpt-4o".to_string())
        .set_prompt_tokens(400)
        .set_completion_tokens(100)
        .set_total_tokens(500)
        .set_elapsed_ms(400)
        .set_tool_calls(0)
        .set_success(false)
        .set_source(UsageEventSource::Scheduled);
    store.record_event(ev1).unwrap();
    store.record_event(ev2).unwrap();
    store.record_event(ev3).unwrap();
    assert!(AgentConfigStore::backup_path_for(&file_path).is_file());
    let reloaded: AnalyticsStore = AnalyticsStore::open(file_path);
    assert_eq!(reloaded.event_count(), 3);
    for gran in AnalyticsGranularity::all() {
        let snap: AnalyticsDashboardSnapshot =
            reloaded.aggregate_with_tz_offset(gran, now_utc, None, 0);
        assert_eq!(snap.get_granularity(), gran);
        assert_eq!(snap.get_series().len(), gran.bucket_count());
        assert_eq!(snap.get_heatmap_7x24().len(), 168);
        assert_eq!(snap.get_total_prompt_tokens(), 3_400);
        assert_eq!(snap.get_total_completion_tokens(), 1_600);
        assert_eq!(snap.get_total_tokens(), 5_000);
        assert_eq!(snap.get_total_turns(), 3);
        assert_eq!(snap.get_total_tool_calls(), 3);
        assert_eq!(snap.get_active_threads(), 2);
        assert_eq!(snap.get_avg_latency_ms(), 800);
        assert_eq!(snap.get_top_model(), "claude-3-7-sonnet");
        assert_eq!(snap.get_models().len(), 2);
        assert!((snap.get_models()[0].get_share_pct() - 60.0).abs() < 0.01);
        assert!((snap.get_models()[1].get_share_pct() - 40.0).abs() < 0.01);
        assert!((snap.get_models()[1].get_success_rate_pct() - 50.0).abs() < 0.01);
        assert_eq!(snap.get_threads().len(), 2);
        assert_eq!(snap.get_threads()[0].get_thread_id(), "thread-alpha");
        assert_eq!(snap.get_threads()[0].get_total_tokens(), 4_500);
        assert_eq!(
            snap.get_threads()[0].get_primary_model(),
            "claude-3-7-sonnet"
        );
    }
    let min_snap: AnalyticsDashboardSnapshot =
        reloaded.aggregate_with_tz_offset(AnalyticsGranularity::Minute, now_utc, None, 0);
    assert_eq!(min_snap.get_series()[57].get_total_tokens(), 1_500);
    assert_eq!(min_snap.get_series()[59].get_label(), "14:30");
    let hour_snap: AnalyticsDashboardSnapshot =
        reloaded.aggregate_with_tz_offset(AnalyticsGranularity::Hour, now_utc, None, 0);
    assert_eq!(hour_snap.get_series()[23].get_total_tokens(), 1_500);
    assert_eq!(hour_snap.get_series()[20].get_total_tokens(), 3_000);
    let day_snap: AnalyticsDashboardSnapshot =
        reloaded.aggregate_with_tz_offset(AnalyticsGranularity::Day, now_utc, None, 0);
    assert_eq!(day_snap.get_series()[29].get_total_tokens(), 4_500);
    assert_eq!(day_snap.get_series()[24].get_total_tokens(), 500);
    let month_snap: AnalyticsDashboardSnapshot =
        reloaded.aggregate_with_tz_offset(AnalyticsGranularity::Month, now_utc, None, 0);
    assert_eq!(month_snap.get_series()[11].get_label(), "2025-06");
    assert_eq!(month_snap.get_series()[11].get_total_tokens(), 5_000);
    let year_snap: AnalyticsDashboardSnapshot =
        reloaded.aggregate_with_tz_offset(AnalyticsGranularity::Year, now_utc, None, 0);
    assert_eq!(year_snap.get_series()[4].get_label(), "2025");
    assert_eq!(year_snap.get_series()[4].get_total_tokens(), 5_000);
    let max_cell: &AnalyticsHeatmapCell = day_snap
        .get_heatmap_7x24()
        .iter()
        .max_by_key(|c: &&AnalyticsHeatmapCell| c.get_value())
        .unwrap();
    assert_eq!(max_cell.get_value(), 3_000);
    assert!((max_cell.get_intensity() - 1.0).abs() < 1e-4);
    let filtered: AnalyticsDashboardSnapshot =
        reloaded.aggregate_with_tz_offset(AnalyticsGranularity::Day, now_utc, Some("gpt-4o"), 0);
    assert_eq!(filtered.get_total_tokens(), 2_000);
    assert_eq!(filtered.get_total_turns(), 2);
    assert_eq!(filtered.get_models().len(), 1);
    assert_eq!(filtered.get_top_model(), "gpt-4o");
    reloaded.clear().unwrap();
    assert_eq!(reloaded.event_count(), 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn aggregate_session_usage_computes_cache_hit_rate_and_excludes_remote_pc_events() {
    let now_utc: u64 = (days_from_civil(2025, 6, 15) * 86_400 + 14 * 3_600 + 30 * 60) as u64;
    let mut local_ev1: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = local_ev1
        .set_timestamp_epoch_secs(now_utc - 60)
        .set_thread_id("local-1".to_string())
        .set_thread_title("Local Cache Test".to_string())
        .set_provider_name("Anthropic".to_string())
        .set_model_id("claude-sonnet-4".to_string())
        .set_prompt_tokens(2_000)
        .set_completion_tokens(500)
        .set_total_tokens(2_500)
        .set_cache_read_tokens(1_500)
        .set_cache_creation_tokens(300)
        .set_elapsed_ms(600)
        .set_success(true);
    let mut local_ev2: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = local_ev2
        .set_timestamp_epoch_secs(now_utc - 30)
        .set_thread_id("local-1".to_string())
        .set_thread_title("Local Cache Test".to_string())
        .set_provider_name("OpenAI".to_string())
        .set_model_id("gpt-5.4".to_string())
        .set_prompt_tokens(2_000)
        .set_completion_tokens(500)
        .set_total_tokens(2_500)
        .set_cache_read_tokens(500)
        .set_cache_creation_tokens(0)
        .set_elapsed_ms(400)
        .set_success(true);
    let mut remote_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = remote_ev
        .set_timestamp_epoch_secs(now_utc - 10)
        .set_thread_id("remote-thread-99".to_string())
        .set_thread_title("Remote Controlled Session".to_string())
        .set_provider_name("Anthropic".to_string())
        .set_model_id("claude-sonnet-4".to_string())
        .set_prompt_tokens(99_000)
        .set_completion_tokens(1_000)
        .set_total_tokens(100_000)
        .set_cache_read_tokens(90_000)
        .set_remote_pc_id(Some("pc-remote-01".to_string()))
        .set_elapsed_ms(1_500)
        .set_success(true);
    let events: Vec<SessionUsageEvent> = vec![local_ev1, local_ev2, remote_ev];
    let snap: AnalyticsDashboardSnapshot =
        aggregate_session_usage(&events, AnalyticsGranularity::Day, now_utc, None, 0);
    assert_eq!(snap.get_total_turns(), 2);
    assert_eq!(snap.get_total_prompt_tokens(), 4_000);
    assert_eq!(snap.get_total_tokens(), 5_000);
    assert_eq!(snap.get_total_cache_read_tokens(), 2_000);
    assert_eq!(snap.get_total_cache_creation_tokens(), 300);
    assert!((snap.get_cache_hit_rate_pct() - 50.0).abs() < 0.01);
    assert_eq!(snap.get_active_threads(), 1);
    let today_bucket: &AnalyticsTimeBucket = &snap.get_series()[29];
    assert_eq!(today_bucket.get_cache_read_tokens(), 2_000);
    assert_eq!(today_bucket.get_cache_creation_tokens(), 300);
    let claude_row: &AnalyticsModelBreakdown = snap
        .get_models()
        .iter()
        .find(|row: &&AnalyticsModelBreakdown| row.get_model_id() == "claude-sonnet-4")
        .unwrap();
    assert_eq!(claude_row.get_cache_read_tokens(), 1_500);
    assert_eq!(claude_row.get_cache_creation_tokens(), 300);
    assert!((claude_row.get_cache_hit_rate_pct() - 75.0).abs() < 0.01);
    let gpt_row: &AnalyticsModelBreakdown = snap
        .get_models()
        .iter()
        .find(|row: &&AnalyticsModelBreakdown| row.get_model_id() == "gpt-5.4")
        .unwrap();
    assert_eq!(gpt_row.get_cache_read_tokens(), 500);
    assert!((gpt_row.get_cache_hit_rate_pct() - 25.0).abs() < 0.01);
}

#[test]
fn round9_efficiency_telemetry_cost_tau_and_ratio_of_totals() {
    let pricing: ModelPricingPerMillion =
        ModelPricingPerMillion::new(2.0, 0.5, 2.5, 8.0, "USD".to_string());
    let cost: f64 =
        AnalyticsStore::estimate_turn_cost(&pricing, 500_000, 1_000_000, 200_000, 250_000);
    assert!((cost - 4.0).abs() < 1e-9);
    let bad_pricing: ModelPricingPerMillion =
        ModelPricingPerMillion::new(-1.0, f64::NAN, f64::INFINITY, -2.0, "USD".to_string());
    assert_eq!(
        AnalyticsStore::estimate_turn_cost(&bad_pricing, 1_000, 1_000, 1_000, 1_000),
        0.0
    );
    let tau: f64 = AnalyticsStore::compute_weighted_tau(100, 500, 50);
    assert!((tau - 400.0).abs() < 1e-9);
    let now_secs: u64 = 1_760_000_000;
    let mut fail_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = fail_ev
        .set_timestamp_epoch_secs(now_secs)
        .set_thread_id("t-1".to_string())
        .set_model_id("m-1".to_string())
        .set_prompt_tokens(400)
        .set_completion_tokens(100)
        .set_model_request_count(2)
        .set_retry_count(2)
        .set_estimated_cost(0.5)
        .set_visible_output_tokens(20)
        .set_followup_user_tokens(30)
        .set_thread_switch_count(1)
        .set_success(false);
    let only_fail: AnalyticsDashboardSnapshot = aggregate_session_usage(
        &[fail_ev.clone()],
        AnalyticsGranularity::Day,
        now_secs,
        None,
        0,
    );
    assert_eq!(only_fail.get_succeeded_tasks(), 0);
    assert_eq!(only_fail.get_tokens_per_success(), 0.0);
    assert_eq!(only_fail.get_requests_per_success(), 0.0);
    assert_eq!(only_fail.get_retries_per_success(), 0.0);
    let mut ok1: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = ok1
        .set_timestamp_epoch_secs(now_secs)
        .set_thread_id("t-1".to_string())
        .set_model_id("m-1".to_string())
        .set_prompt_tokens(1_000)
        .set_cache_read_tokens(800)
        .set_completion_tokens(100)
        .set_model_request_count(3)
        .set_retry_count(0)
        .set_estimated_cost(1.25)
        .set_visible_output_tokens(80)
        .set_followup_user_tokens(0)
        .set_thread_switch_count(2)
        .set_success(true);
    let mut ok2: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = ok2
        .set_timestamp_epoch_secs(now_secs)
        .set_thread_id("t-2".to_string())
        .set_model_id("m-1".to_string())
        .set_prompt_tokens(400)
        .set_cache_read_tokens(200)
        .set_completion_tokens(0)
        .set_model_request_count(1)
        .set_retry_count(0)
        .set_estimated_cost(0.25)
        .set_visible_output_tokens(10)
        .set_followup_user_tokens(15)
        .set_thread_switch_count(0)
        .set_success(true);
    let snap: AnalyticsDashboardSnapshot = aggregate_session_usage(
        &[fail_ev, ok1, ok2],
        AnalyticsGranularity::Day,
        now_secs,
        None,
        0,
    );
    assert_eq!(snap.get_succeeded_tasks(), 2);
    assert_eq!(snap.get_total_tokens(), 2_000);
    assert_eq!(snap.get_total_cache_read_tokens(), 1_000);
    assert_eq!(snap.get_total_uncached_prompt_tokens(), 800);
    assert_eq!(snap.get_total_model_requests(), 6);
    assert_eq!(snap.get_total_retries(), 2);
    assert!((snap.get_total_estimated_cost() - 2.0).abs() < 1e-9);
    assert!((snap.get_tokens_per_success() - 1_000.0).abs() < 1e-9);
    assert!((snap.get_requests_per_success() - 3.0).abs() < 1e-9);
    assert!((snap.get_retries_per_success() - 1.0).abs() < 1e-9);
    assert!((snap.get_weighted_tau() - 1_800.0).abs() < 1e-9);
    assert_eq!(snap.get_total_visible_output_tokens(), 110);
    assert_eq!(snap.get_total_followup_user_tokens(), 45);
    assert_eq!(snap.get_total_thread_switches(), 3);
}

#[test]
fn analytics_store_in_memory_sentinel_path_creates_no_files_on_disk() {
    let dir: PathBuf = make_temp_dir("analytics-memory-sentinel");
    let mem_dir: PathBuf = dir.join(":memory:");
    let mem_file: PathBuf = mem_dir.join(ANALYTICS_FILE_NAME);
    let store: AnalyticsStore = AnalyticsStore::open(mem_file.clone());
    let mut ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = ev
        .set_timestamp_epoch_secs(1_760_000_000)
        .set_thread_id("mem-t-1".to_string())
        .set_model_id("gpt-5".to_string())
        .set_prompt_tokens(100)
        .set_completion_tokens(50)
        .set_total_tokens(150)
        .set_success(true);
    store.record_event(ev).unwrap();
    assert_eq!(store.event_count(), 1);
    assert!(!mem_dir.exists());
    assert!(!mem_file.exists());
    store.clear().unwrap();
    assert_eq!(store.event_count(), 0);
    assert!(!mem_dir.exists());
    let bare_store: AnalyticsStore = AnalyticsStore::open(PathBuf::from(":memory:"));
    bare_store
        .record_event(SessionUsageEvent::default())
        .unwrap();
    assert_eq!(bare_store.event_count(), 1);
    assert!(!Path::new(":memory:").exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
