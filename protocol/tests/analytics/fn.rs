use super::*;

#[test]
fn analytics_granularity_and_usage_event_sanitize_and_roundtrip_json() {
    let all: [AnalyticsGranularity; 5] = AnalyticsGranularity::all();
    assert_eq!(all.len(), 5);
    assert_eq!(AnalyticsGranularity::Minute.bucket_count(), 60);
    assert_eq!(AnalyticsGranularity::Hour.bucket_count(), 24);
    assert_eq!(AnalyticsGranularity::Day.bucket_count(), 30);
    assert_eq!(AnalyticsGranularity::Month.bucket_count(), 12);
    assert_eq!(AnalyticsGranularity::Year.bucket_count(), 5);
    for (idx, gran) in all.iter().copied().enumerate() {
        assert_eq!(gran.to_index(), idx);
        assert_eq!(AnalyticsGranularity::from_index(idx), gran);
        assert!(!gran.label().is_empty());
    }
    assert_eq!(
        AnalyticsGranularity::from_index(99),
        AnalyticsGranularity::Day
    );
    assert_eq!(UsageEventSource::Chat.label(), ANALYTICS_SOURCE_CHAT_LABEL);
    assert_eq!(
        UsageEventSource::Scheduled.label(),
        ANALYTICS_SOURCE_SCHEDULED_LABEL
    );
    assert_eq!(
        UsageEventSource::SubAgent.label(),
        ANALYTICS_SOURCE_SUBAGENT_LABEL
    );
    let mut event: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = event
        .set_timestamp_epoch_secs(1_733_560_000)
        .set_thread_id("  th-1  ".to_string())
        .set_thread_title("  Build Analytics  ".to_string())
        .set_provider_name("  OpenAI  ".to_string())
        .set_model_id("  gpt-4o  ".to_string())
        .set_prompt_tokens(1_200)
        .set_completion_tokens(450)
        .set_total_tokens(0)
        .set_elapsed_ms(820)
        .set_tool_calls(2)
        .set_success(true)
        .set_source(UsageEventSource::Chat);
    let clean: SessionUsageEvent = event.sanitized();
    assert_eq!(clean.get_thread_id(), "th-1");
    assert_eq!(clean.get_thread_title(), "Build Analytics");
    assert_eq!(clean.get_provider_name(), "OpenAI");
    assert_eq!(clean.get_model_id(), "gpt-4o");
    assert_eq!(clean.get_total_tokens(), 1_650);
    let encoded: String = to_string(&clean).unwrap();
    let decoded: SessionUsageEvent = from_str(&encoded).unwrap();
    assert_eq!(decoded, clean);
    let empty_snap: AnalyticsDashboardSnapshot =
        AnalyticsDashboardSnapshot::empty(AnalyticsGranularity::Hour);
    assert_eq!(empty_snap.get_granularity(), AnalyticsGranularity::Hour);
    assert_eq!(empty_snap.get_total_tokens(), 0);
}

#[test]
fn session_usage_and_analytics_snapshot_preserve_cache_tokens_and_remote_pc_id() {
    let legacy_json: &str = "{\"timestamp_epoch_secs\":1700000000,\"thread_id\":\"th-old\",\"prompt_tokens\":1000,\"completion_tokens\":200,\"total_tokens\":1200,\"success\":true}";
    let legacy_decoded: SessionUsageEvent = from_str(legacy_json).unwrap();
    assert_eq!(legacy_decoded.get_cache_read_tokens(), 0);
    assert_eq!(legacy_decoded.get_cache_creation_tokens(), 0);
    assert_eq!(legacy_decoded.try_get_remote_pc_id(), None);
    let mut cached_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = cached_ev
        .set_timestamp_epoch_secs(1_733_600_000)
        .set_thread_id("th-cache".to_string())
        .set_model_id("claude-sonnet-4".to_string())
        .set_prompt_tokens(2_000)
        .set_completion_tokens(300)
        .set_total_tokens(2_300)
        .set_cache_read_tokens(1_500)
        .set_cache_creation_tokens(400)
        .set_remote_pc_id(Some("  pc-studio  ".to_string()))
        .set_success(true);
    let sanitized: SessionUsageEvent = cached_ev.sanitized();
    assert_eq!(sanitized.get_cache_read_tokens(), 1_500);
    assert_eq!(sanitized.get_cache_creation_tokens(), 400);
    assert_eq!(sanitized.try_get_remote_pc_id(), Some("pc-studio"));
    let mut blank_remote: SessionUsageEvent = sanitized.clone();
    let _: &mut SessionUsageEvent = blank_remote.set_remote_pc_id(Some("   ".to_string()));
    assert_eq!(blank_remote.sanitized().try_get_remote_pc_id(), None);
    let mut bucket: AnalyticsTimeBucket = AnalyticsTimeBucket::default();
    let _: &mut AnalyticsTimeBucket = bucket
        .set_cache_read_tokens(900)
        .set_cache_creation_tokens(100);
    assert_eq!(bucket.get_cache_read_tokens(), 900);
    assert_eq!(bucket.get_cache_creation_tokens(), 100);
    let mut model_row: AnalyticsModelBreakdown = AnalyticsModelBreakdown::default();
    let _: &mut AnalyticsModelBreakdown = model_row
        .set_cache_read_tokens(1_500)
        .set_cache_creation_tokens(400)
        .set_cache_hit_rate_pct(75.0);
    assert_eq!(model_row.get_cache_read_tokens(), 1_500);
    assert_eq!(model_row.get_cache_creation_tokens(), 400);
    assert!((model_row.get_cache_hit_rate_pct() - 75.0).abs() < 0.01);
    let mut snap: AnalyticsDashboardSnapshot =
        AnalyticsDashboardSnapshot::empty(AnalyticsGranularity::Day);
    let _: &mut AnalyticsDashboardSnapshot = snap
        .set_total_cache_read_tokens(1_500)
        .set_total_cache_creation_tokens(400)
        .set_cache_hit_rate_pct(75.0);
    let encoded: String = to_string(&snap).unwrap();
    let decoded: AnalyticsDashboardSnapshot = from_str(&encoded).unwrap();
    assert_eq!(decoded.get_total_cache_read_tokens(), 1_500);
    assert_eq!(decoded.get_total_cache_creation_tokens(), 400);
    assert!((decoded.get_cache_hit_rate_pct() - 75.0).abs() < 0.01);
}
