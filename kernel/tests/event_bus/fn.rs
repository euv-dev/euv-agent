use super::*;

#[test]
fn plugin_event_bus_publishes_polls_and_bounds_ring_buffer() {
    let mut bus: PluginEventBus = PluginEventBus::create();
    assert_eq!(bus.latest_seq(), 0);
    let first: u64 = bus.publish(
        PLUGIN_ID_CORE_CHAT,
        PluginEventKind::PluginRegistered,
        "init".to_string(),
    );
    assert_eq!(first, 1);
    assert_eq!(bus.latest_seq(), 1);
    let mut last: u64 = first;
    for idx in 0..300_usize {
        last = bus.publish(
            PLUGIN_ID_CORE_PLUGINS,
            PluginEventKind::Custom,
            format!("event-{idx}"),
        );
    }
    assert_eq!(bus.get_events().len(), MAX_PLUGIN_EVENTS);
    assert_eq!(bus.latest_seq(), last);
    let tail: Vec<PluginEvent> = bus.poll_since(last.saturating_sub(3));
    assert_eq!(tail.len(), 3);
    bus.clear();
    assert!(bus.get_events().is_empty());
    let next_after_clear: u64 = bus.publish(
        PLUGIN_ID_CORE_THEME,
        PluginEventKind::Custom,
        "after-clear".to_string(),
    );
    assert_eq!(next_after_clear, last.saturating_add(1));
}
