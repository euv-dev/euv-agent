use super::*;

/// Browser `requestAnimationFrame` callback closure alias.
pub(crate) type WebRafCallback = Closure<dyn FnMut(f64)>;
