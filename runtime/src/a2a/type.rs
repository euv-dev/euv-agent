use super::*;

/// Pluggable task execution callback invoked by the local A2A server with `(task_id, context_id, user_text)`.
pub type A2aTaskExecutor = Arc<dyn Fn(&str, &str, &str) -> Result<String, String> + Send + Sync>;
