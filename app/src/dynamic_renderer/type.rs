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

/// Borrowed shared handler, initial-state, loop-local, and app-identity refs passed into `Canvas2d` / `GameCanvas` event dispatchers.
pub(crate) type CanvasScriptCtxRefs<'a> = (
    &'a Rc<BTreeMap<String, Vec<DynamicLogicOp>>>,
    &'a Rc<BTreeMap<String, Value>>,
    &'a Rc<BTreeMap<String, Value>>,
    &'a Rc<(String, String)>,
);

/// Reactive signal triple `(running, app_state, toast)` driving an interactive `Canvas2d` / `GameCanvas` tick loop.
pub(crate) type CanvasGameSignals = (
    Signal<bool>,
    Signal<BTreeMap<String, Value>>,
    Signal<String>,
);
