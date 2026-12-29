use super::*;

/// Browser `requestAnimationFrame` callback closure alias.
pub(crate) type WebRafCallback = Closure<dyn FnMut(f64)>;

/// Browser DOM event listener closure alias retained for singleton IME proxy lifetime.
pub(crate) type WebEventCallback = Closure<dyn FnMut(JsValue)>;

/// Retained `matchMedia("(resolution: <dpr>dppx)")` watcher pair re-armed across display/zoom transitions.
pub(crate) type WebDprWatcher = RefCell<Option<(MediaQueryList, Closure<dyn FnMut(JsValue)>)>>;

/// Shared batch accumulator collecting asynchronously read browser paste/drop files before staging into chat.
pub(crate) type WebFileIngestBatch = Rc<RefCell<(usize, Vec<LlmMediaAttachment>, Option<String>)>>;
