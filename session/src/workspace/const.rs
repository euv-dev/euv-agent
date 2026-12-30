/// Default plugin registry configuration filename inside the agent data directory.
pub const FILE_PLUGINS_JSON: &str = "plugins.json";

/// Default directory name housing dynamically imported external plugins.
pub const DIR_PLUGINS: &str = "plugins";

/// Default maximum number of point-in-time session snapshots retained per conversation thread.
pub const DEFAULT_SNAPSHOT_MAX_KEEP: usize = 30;

/// Sandbox network preference string denoting `DenyAll`.
pub(crate) const SB_NET_DENY_ALL: &str = "deny_all";

/// Sandbox network preference string denoting `LoopbackOnly`.
pub(crate) const SB_NET_LOOPBACK_ONLY: &str = "loopback_only";

/// Sandbox network preference string denoting `AllowAll`.
pub(crate) const SB_NET_ALLOW_ALL: &str = "allow_all";

/// Sandbox network preference prefix denoting `AllowHosts(...)`.
pub(crate) const SB_NET_ALLOW_HOSTS_PREFIX: &str = "allow_hosts:";

/// Prefix used to generate deterministic unique snapshot identifiers.
pub(crate) const SNAPSHOT_ID_PREFIX: &str = "snap-";

/// Automatic safety snapshot label recorded immediately prior to rollback.
pub(crate) const SNAPSHOT_LABEL_BEFORE_ROLLBACK: &str = "Before rollback";
