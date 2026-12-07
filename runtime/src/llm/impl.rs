use super::*;

/// Doom-loop detection and recovery helpers for [`ToolCallLoopGuard`].
impl ToolCallLoopGuard {
    /// Records a tool call outcome and returns a corrective hint once the same failing call repeats.
    ///
    /// # Arguments
    ///
    /// - `&str` - Invoked tool name.
    /// - `&str` - Canonical normalized JSON arguments string.
    /// - `bool` - `true` when the tool execution returned an error or failure status.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Actionable corrective strategy hint when the repeat threshold is reached.
    pub fn record_outcome(
        &mut self,
        tool_name: &str,
        normalized_args: &str,
        is_error: bool,
    ) -> Option<String> {
        let key: (String, String) = (tool_name.to_string(), normalized_args.to_string());
        if !is_error {
            let _: Option<usize> = self.get_mut_error_counts().remove(&key);
            return None;
        }
        let entry: &mut usize = self.get_mut_error_counts().entry(key).or_insert(0);
        *entry = entry.saturating_add(1);
        let count: usize = *entry;
        if count >= DOOM_LOOP_ERROR_THRESHOLD {
            Some(format!(
                "Tool `{tool_name}` failed {count} times with identical arguments. Stop repeating the same failing call; inspect workspace state with `list_directory` or `read_file` and adjust your strategy."
            ))
        } else {
            None
        }
    }
}
