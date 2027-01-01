use super::*;

pub(crate) static SKILL_SPARSE_ROUTER_CACHE: OnceLock<RwLock<Option<CachedSkillRouter>>> =
    OnceLock::new();
