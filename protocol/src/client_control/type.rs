use super::*;

/// Thread-safe host callback executing a [`ClientControlAction`] and returning structured JSON output.
pub type ClientControlHandler =
    Arc<dyn Fn(ClientControlAction) -> Result<serde_json::Value, String> + Send + Sync>;
