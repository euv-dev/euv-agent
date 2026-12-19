mod r#const;
#[cfg(not(target_arch = "wasm32"))]
mod r#enum;
mod r#fn;
mod r#impl;
#[cfg(not(target_arch = "wasm32"))]
mod r#static;
mod r#struct;
#[cfg(not(target_arch = "wasm32"))]
mod r#type;

pub use {r#const::*, r#struct::*};

pub(crate) use r#fn::*;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use {r#enum::*, r#static::*, r#type::*};

use super::*;
