use super::*;

/// Typed cross-component workspace notification event dispatched via `emit!` and subscribed via `on!`.
#[event]
#[derive(Data, Debug, PartialEq)]
pub struct WorkspaceNoticeEvent {
    /// Logical source component or subsystem emitting the notice.
    pub(crate) source: String,
    /// Human-readable status or telemetry notice payload.
    pub(crate) message: String,
    /// Monotonic event sequence number.
    #[get(type(copy))]
    pub(crate) seq: u64,
}

/// App-wide reactive workspace lifecycle and event telemetry store managed via `#[store]` and `state!(global ...)`.
#[store]
#[derive(Data, Debug, Default, PartialEq)]
pub struct WorkspaceRuntimeStore {
    /// Total root workspace mount invocations recorded by `Lifecycle::on_mount`.
    #[get(type(copy))]
    pub(crate) mount_count: u32,
    /// Total root workspace activation invocations recorded by `Lifecycle::on_activate`.
    #[get(type(copy))]
    pub(crate) activate_count: u32,
    /// Total root workspace freeze invocations recorded by `Lifecycle::on_freeze`.
    #[get(type(copy))]
    pub(crate) freeze_count: u32,
    /// Total `WorkspaceNoticeEvent` notifications processed globally.
    #[get(type(copy))]
    pub(crate) notice_count: u64,
    /// Latest `WorkspaceNoticeEvent` source identifier.
    pub(crate) last_notice_source: String,
    /// Latest `WorkspaceNoticeEvent` message payload.
    pub(crate) last_notice_message: String,
}

/// Declarative root workspace component mounting the adaptive PC, Tablet, and Mobile agent shell with `PageRetention::Freeze` lifecycle hooks.
#[component(lifecycle)]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct AgentWorkspaceRoot {
    /// Shared reactive agent client state backing all workspace panes and overlays.
    #[debug(skip)]
    #[prop(custom)]
    pub(crate) state: Option<AgentClientState>,
}
