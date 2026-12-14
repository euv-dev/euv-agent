use super::*;

pub(super) static VOICE_BRIDGE_TEST_LOCK: OnceLock<RwLock<()>> = OnceLock::new();
