use super::*;

/// Shared handler, initial state, loop-local, and app identity `(app_id, app_title)` context maps passed while mounting `LiveEuvApp` dynamic nodes.
pub(crate) type DynamicNodeCtxMaps = (
    Rc<BTreeMap<String, Vec<DynamicLogicOp>>>,
    Rc<BTreeMap<String, Value>>,
    Rc<BTreeMap<String, Value>>,
    Rc<(String, String)>,
);

/// Borrowed execution context shared by recursive dynamic logic operations.
pub(crate) type DynamicLogicExecutionContext<'a> = (
    &'a BTreeMap<String, Vec<DynamicLogicOp>>,
    &'a BTreeMap<String, Value>,
    &'a BTreeMap<String, Value>,
    &'a str,
    &'a str,
);
