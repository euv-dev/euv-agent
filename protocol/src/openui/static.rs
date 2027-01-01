use super::*;

pub(crate) static EMPTY_OPENUI_OPTS: OnceLock<BTreeMap<String, OpenUiExpr>> = OnceLock::new();
