use super::*;

/// Callback invoked by active chat mode banner action controls.
pub type ChatModeActionHandler = Rc<dyn Fn()>;
