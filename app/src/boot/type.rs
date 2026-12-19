use super::*;

/// Browser `requestAnimationFrame` callback closure alias.
pub(crate) type WebRafCallback = Closure<dyn FnMut(f64)>;

/// Browser DOM event listener closure alias retained for singleton IME proxy lifetime.
pub(crate) type WebEventCallback = Closure<dyn FnMut(JsValue)>;
