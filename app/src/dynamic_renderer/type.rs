use super::*;

/// Shared handler, initial state, loop-local, and app identity `(app_id, app_title)` context maps passed while mounting `LiveEuvApp` dynamic nodes.
pub(crate) type DynamicNodeCtxMaps = (
    Rc<BTreeMap<String, Vec<DynamicLogicOp>>>,
    Rc<BTreeMap<String, Value>>,
    Rc<BTreeMap<String, Value>>,
    Rc<(String, String)>,
);
