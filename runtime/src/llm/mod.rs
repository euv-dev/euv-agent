mod r#const;
#[cfg(not(target_arch = "wasm32"))]
mod r#enum;
mod r#fn;
mod r#impl;
mod r#static;
mod r#struct;
mod r#type;

pub use {r#const::*, r#struct::*, r#type::*};

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#enum::*;
pub(crate) use {r#fn::*, r#static::*};

use super::*;
