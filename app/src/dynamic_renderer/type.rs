use super::*;

/// Shared handler, initial state, and loop-local context maps passed while mounting `LiveEuvApp` dynamic nodes.
pub(crate) type DynamicNodeCtxMaps = (
    Rc<BTreeMap<String, Vec<DynamicLogicOp>>>,
    Rc<BTreeMap<String, Value>>,
    Rc<BTreeMap<String, Value>>,
);
