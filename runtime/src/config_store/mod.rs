#[cfg(not(target_arch = "wasm32"))]
mod r#const;
mod r#fn;
mod r#impl;
#[cfg(not(target_arch = "wasm32"))]
mod r#static;
mod r#struct;
#[cfg(not(target_arch = "wasm32"))]
mod r#type;

pub use r#struct::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#const::*;
pub(crate) use r#fn::*;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#static::*;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#type::*;

use super::*;
