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
