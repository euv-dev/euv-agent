use super::*;

pub(crate) type McpTomlFlush = for<'a> fn(
    &mut ProgressiveContextState,
    &mut Option<String>,
    &'a str,
    RuleScope,
    &mut String,
    &mut String,
    &mut Vec<String>,
    &mut Vec<String>,
    &mut bool,
);
