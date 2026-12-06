use super::*;

/// Monotonic event entry published on the synchronous [`PluginEventBus`].
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct PluginEvent {
    /// Monotonically increasing event sequence number.
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Originating plugin identifier.
    pub(crate) plugin_id: String,
    /// Event category.
    #[get(type(copy))]
    pub(crate) kind: PluginEventKind,
    /// Concise human-readable summary.
    pub(crate) summary: String,
}

/// Bounded synchronous pub/sub event bus shared across plugins and the host shell.
#[derive(Clone, Data, Debug, Default)]
pub struct PluginEventBus {
    /// Ordered bounded event ring buffer.
    pub(crate) events: Vec<PluginEvent>,
    /// Next sequence identifier assigned to published events.
    #[get(type(copy))]
    pub(crate) next_seq: u64,
}
