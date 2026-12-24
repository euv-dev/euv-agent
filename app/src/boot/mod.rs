mod r#const;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod r#enum;
mod r#fn;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod r#static;
mod r#struct;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod r#type;

pub use {r#const::*, r#struct::*};

pub(crate) use r#fn::*;

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) use {r#enum::*, r#static::*, r#type::*};

use super::*;
