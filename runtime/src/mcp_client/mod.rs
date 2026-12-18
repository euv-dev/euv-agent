mod r#const;
#[cfg(not(target_arch = "wasm32"))]
mod r#enum;
mod r#fn;
mod r#impl;
#[cfg(not(target_arch = "wasm32"))]
mod r#static;
mod r#struct;

pub use {r#const::*, r#struct::*};

pub(crate) use r#fn::*;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use {r#enum::*, r#static::*};

use super::*;
