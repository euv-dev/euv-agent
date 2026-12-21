mod r#const;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod r#static;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod r#struct;
mod r#type;

#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
mod r#fn;

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub use r#struct::*;
pub use {r#const::*, r#type::*};

#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) use r#fn::*;

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) use r#static::*;

use super::*;
