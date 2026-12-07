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
