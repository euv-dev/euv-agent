use super::*;

/// Tracks repeated failing `(tool_name, canonical_args)` calls within an agent turn to break doom loops.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct ToolCallLoopGuard {
    /// Error counts indexed by `(tool_name, canonical_normalized_args_json)`.
    pub(crate) error_counts: BTreeMap<(String, String), usize>,
}
