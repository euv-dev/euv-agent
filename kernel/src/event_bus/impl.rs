use super::*;

/// Behavioral methods for [`PluginEventBus`].
impl PluginEventBus {
    /// Creates an empty [`PluginEventBus`] starting at sequence `1`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized synchronous event bus.
    #[must_use]
    pub fn create() -> Self {
        Self {
            events: Vec::new(),
            next_seq: 1,
        }
    }

    /// Publishes an event onto the ring buffer and returns its assigned monotonic sequence number.
    ///
    /// # Arguments
    ///
    /// - `&str` - Originating plugin identifier.
    /// - `PluginEventKind` - Event category.
    /// - `String` - Short human-readable summary.
    ///
    /// # Returns
    ///
    /// - `u64` - Assigned monotonic event sequence number.
    pub fn publish(&mut self, plugin_id: &str, kind: PluginEventKind, summary: String) -> u64 {
        let seq: u64 = self.get_next_seq().max(1);
        let _: &mut Self = self.set_next_seq(seq.saturating_add(1));
        let event: PluginEvent = PluginEvent::new(seq, plugin_id.to_string(), kind, summary);
        let list: &mut Vec<PluginEvent> = self.get_mut_events();
        list.push(event);
        if list.len() > MAX_PLUGIN_EVENTS {
            let overflow: usize = list.len() - MAX_PLUGIN_EVENTS;
            let _: Vec<PluginEvent> = list.drain(0..overflow).collect();
        }
        seq
    }

    /// Returns all retained events whose sequence number is strictly greater than `last_seq`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Exclusive lower-bound sequence cursor.
    ///
    /// # Returns
    ///
    /// - `Vec<PluginEvent>` - Cloned events emitted after `last_seq`.
    #[must_use]
    pub fn poll_since(&self, last_seq: u64) -> Vec<PluginEvent> {
        self.get_events()
            .iter()
            .filter(|ev: &&PluginEvent| ev.get_seq() > last_seq)
            .cloned()
            .collect()
    }

    /// Returns the most recently assigned event sequence number (`0` when empty).
    ///
    /// # Returns
    ///
    /// - `u64` - Latest published sequence number.
    #[must_use]
    pub fn latest_seq(&self) -> u64 {
        self.get_events()
            .last()
            .map(|ev: &PluginEvent| ev.get_seq())
            .unwrap_or(0)
    }

    /// Clears all buffered events while preserving the monotonic sequence counter.
    pub fn clear(&mut self) {
        self.get_mut_events().clear();
    }
}
