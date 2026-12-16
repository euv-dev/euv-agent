mod r#const;
#[cfg(target_arch = "wasm32")]
mod r#static;
#[cfg(target_arch = "wasm32")]
mod r#struct;
mod r#type;

#[cfg(any(test, target_arch = "wasm32"))]
mod r#fn;

#[cfg(target_arch = "wasm32")]
pub use r#struct::*;
pub use {r#const::*, r#type::*};

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) use r#fn::*;

#[cfg(target_arch = "wasm32")]
pub(crate) use r#static::*;

use super::*;
