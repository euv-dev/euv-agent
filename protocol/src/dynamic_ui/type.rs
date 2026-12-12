use super::*;

/// Borrowed handler, initial state, scoped local, and application identity context for dynamic logic recursion.
pub(crate) type DynamicLogicExecutionContext<'a> = (
    &'a BTreeMap<String, Vec<DynamicLogicOp>>,
    &'a BTreeMap<String, serde_json::Value>,
    &'a BTreeMap<String, serde_json::Value>,
    &'a str,
);
